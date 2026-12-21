use std::fs;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use md5::{Digest, Md5};
use wharf_files::DriveRoot;

use crate::{
    CompletePart, HashedFile, ObjectRecord, ObjectWriter, PartId, Placement, PutDetails, S3Error,
    S3Folders, S3Key, SavedPart, UploadInfo,
};

pub struct MultipartStore {
    root: DriveRoot,
    folder: PathBuf,
}

impl MultipartStore {
    const FOLDER: [&'static str; 2] = [".wharf", "multipart"];
    const INFO: &'static str = "upload.json";
    const OBJECT: &'static str = "object";
    const MOST_PARTS: u32 = 10_000;
    const ID_LENGTH: usize = 32;
    const COPY_BYTES: usize = 4 * 1024 * 1024;
    const KEEP_SECONDS: u64 = 7 * 24 * 60 * 60;
    const PART_ENDING: &'static str = "part";

    pub fn open(root: &DriveRoot) -> Self {
        let folder = Self::FOLDER
            .iter()
            .fold(root.real().to_path_buf(), |path, part| path.join(part));
        Self {
            root: root.clone(),
            folder,
        }
    }

    pub fn create(&self, info: &UploadInfo) -> Result<String, S3Error> {
        S3Key::parse(&info.key)?;
        let id = uuid::Uuid::new_v4().simple().to_string();
        let upload = self.folder.join(&id);
        fs::create_dir_all(&upload)?;
        let text = serde_json::to_vec(info).map_err(std::io::Error::other)?;
        fs::write(upload.join(Self::INFO), text)?;
        Ok(id)
    }

    pub fn info(&self, id: &str) -> Result<UploadInfo, S3Error> {
        let text = fs::read(self.upload_folder(id)?.join(Self::INFO)).map_err(Self::missing)?;
        serde_json::from_slice(&text).map_err(|_| S3Error::NoSuchUpload)
    }

    pub fn uploads(&self) -> Vec<(String, UploadInfo)> {
        let entries = fs::read_dir(&self.folder).into_iter().flatten().flatten();
        let mut uploads: Vec<(String, UploadInfo)> = entries
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter_map(|id| self.info(&id).ok().map(|info| (id, info)))
            .collect();
        uploads.sort_by(|one, other| {
            (&one.1.key, one.1.started).cmp(&(&other.1.key, other.1.started))
        });
        uploads
    }

    pub fn parts(&self, id: &str) -> Result<Vec<SavedPart>, S3Error> {
        let folder = self.upload_folder(id)?;
        let mut parts: Vec<SavedPart> = fs::read_dir(&folder)?
            .flatten()
            .filter_map(|entry| Self::saved_part(&folder, &entry.path()))
            .collect();
        parts.sort_by_key(|part| part.number);
        Ok(parts)
    }

    fn saved_part(folder: &Path, path: &Path) -> Option<SavedPart> {
        let is_part = path.extension() == Some(Self::PART_ENDING.as_ref());
        let number: u32 = path
            .file_stem()?
            .to_str()?
            .parse()
            .ok()
            .filter(|_| is_part)?;
        let digest = fs::read(folder.join(Self::digest_name(number))).ok()?;
        let metadata = fs::metadata(path).ok()?;
        Some(SavedPart {
            number,
            etag: format!("\"{}\"", hex::encode(digest)),
            size: metadata.len(),
            modified: metadata.modified().ok()?,
        })
    }

    pub fn drop_old(&self, now: u64) {
        let uploads = fs::read_dir(&self.folder).into_iter().flatten().flatten();
        uploads
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|id| self.is_old(id, now))
            .for_each(|id| drop(self.abort(&id)));
    }

    fn is_old(&self, id: &str, now: u64) -> bool {
        self.info(id)
            .is_ok_and(|info| info.started.saturating_add(Self::KEEP_SECONDS) < now)
    }

    pub fn size_of(&self, id: &str) -> Result<u64, S3Error> {
        self.size_beside(&PartId {
            upload: id.to_string(),
            number: 0,
        })
    }

    pub fn size_beside(&self, part: &PartId) -> Result<u64, S3Error> {
        let own = Self::part_name(part.number);
        let files = fs::read_dir(self.upload_folder(&part.upload)?)?;
        Ok(files
            .flatten()
            .filter(|entry| entry.file_name() != own.as_str())
            .filter(|entry| entry.path().extension() == Some(Self::PART_ENDING.as_ref()))
            .filter_map(|entry| entry.metadata().ok())
            .map(|metadata| metadata.len())
            .sum())
    }

    pub fn part_file(&self, part: &PartId) -> Result<HashedFile, S3Error> {
        Self::check_number(part.number)?;
        let path = self
            .upload_folder(&part.upload)?
            .join(Self::work_name(part.number));
        let _ = fs::remove_file(&path);
        Ok(HashedFile::create(&path)?)
    }

    pub fn save_part(
        &self,
        part: &PartId,
        file: HashedFile,
        details: &PutDetails,
    ) -> Result<String, S3Error> {
        let (path, digest) = file.close()?;
        let checked = details.check_digest(&digest);
        checked.inspect_err(|_| drop(fs::remove_file(&path)))?;
        let folder = self.upload_folder(&part.upload)?;
        fs::rename(&path, folder.join(Self::part_name(part.number)))?;
        fs::write(folder.join(Self::digest_name(part.number)), digest)?;
        Ok(format!("\"{}\"", hex::encode(digest)))
    }

    pub fn copy_part(
        &self,
        source: &Path,
        range: Option<(u64, u64)>,
        mut file: HashedFile,
    ) -> Result<HashedFile, S3Error> {
        let copied = Self::copy_range(source, range, &mut file);
        copied.map(|_| file).map_err(S3Error::from)
    }

    pub fn complete(&self, id: &str, parts: &[CompletePart]) -> Result<ObjectRecord, S3Error> {
        let info = self.info(id)?;
        let folder = self.upload_folder(id)?;
        Self::check_order(parts)?;
        let digests = parts
            .iter()
            .map(|part| Self::matching_digest(&folder, part))
            .collect::<Result<Vec<_>, _>>()?;
        let joined = Self::join_parts(&folder, parts)?;
        let etag = Self::etag_of(&digests);
        let key = S3Key::parse(&info.key)?;
        let target = S3Folders::make(self.root.real(), &key.segments())?.join(&key.name);
        let placement = Placement {
            part: joined,
            target,
            etag,
            meta: info.meta,
        };
        let record = ObjectWriter::place(&self.root, placement)?;
        let _ = fs::remove_dir_all(&folder);
        Ok(record)
    }

    pub fn abort(&self, id: &str) -> Result<(), S3Error> {
        let folder = self.upload_folder(id)?;
        fs::remove_dir_all(folder).map_err(Self::missing)
    }

    fn upload_folder(&self, id: &str) -> Result<PathBuf, S3Error> {
        let plain = id.len() == Self::ID_LENGTH && id.bytes().all(|byte| byte.is_ascii_hexdigit());
        let folder = self.folder.join(id);
        (plain && folder.is_dir())
            .then_some(folder)
            .ok_or(S3Error::NoSuchUpload)
    }

    fn check_number(number: u32) -> Result<(), S3Error> {
        match (1..=Self::MOST_PARTS).contains(&number) {
            true => Ok(()),
            false => Err(S3Error::InvalidArgument(String::from(
                "Part number must be from 1 to 10000.",
            ))),
        }
    }

    fn check_order(parts: &[CompletePart]) -> Result<(), S3Error> {
        let ordered =
            !parts.is_empty() && parts.windows(2).all(|pair| pair[0].number < pair[1].number);
        ordered.then_some(()).ok_or(S3Error::InvalidPartOrder)
    }

    fn matching_digest(folder: &Path, part: &CompletePart) -> Result<Vec<u8>, S3Error> {
        let digest = fs::read(folder.join(Self::digest_name(part.number)))
            .map_err(|_| S3Error::InvalidPart)?;
        let same = hex::encode(&digest) == part.etag.trim_matches('"');
        same.then_some(digest).ok_or(S3Error::InvalidPart)
    }

    fn join_parts(folder: &Path, parts: &[CompletePart]) -> Result<PathBuf, S3Error> {
        let joined = folder.join(Self::OBJECT);
        let first = parts.first().ok_or(S3Error::InvalidPart)?;
        fs::rename(folder.join(Self::part_name(first.number)), &joined)?;
        let mut out = fs::File::options().append(true).open(&joined)?;
        for part in &parts[1..] {
            let path = folder.join(Self::part_name(part.number));
            std::io::copy(&mut fs::File::open(&path)?, &mut out)?;
            fs::remove_file(path)?;
        }
        out.sync_all()?;
        Ok(joined)
    }

    fn etag_of(digests: &[Vec<u8>]) -> String {
        let mut hasher = Md5::new();
        digests.iter().for_each(|digest| hasher.update(digest));
        format!("\"{}-{}\"", hex::encode(hasher.finalize()), digests.len())
    }

    fn copy_range(
        source: &Path,
        range: Option<(u64, u64)>,
        file: &mut HashedFile,
    ) -> std::io::Result<()> {
        let mut input = fs::File::open(source)?;
        let length = input.metadata()?.len();
        let (first, last) = range.unwrap_or((0, length.saturating_sub(1)));
        Self::check_inside(last, length)?;
        std::io::Seek::seek(&mut input, std::io::SeekFrom::Start(first))?;
        let mut left = (last + 1 - first).min(length);
        let mut buffer = vec![0u8; Self::COPY_BYTES];
        while left > 0 {
            let wanted = usize::try_from(left)
                .unwrap_or(usize::MAX)
                .min(buffer.len());
            input.read_exact(&mut buffer[..wanted])?;
            file.write(&buffer[..wanted])?;
            left -= wanted as u64;
        }
        Ok(())
    }

    fn check_inside(last: u64, length: u64) -> std::io::Result<()> {
        match last < length || length == 0 {
            true => Ok(()),
            false => Err(std::io::Error::new(
                ErrorKind::InvalidInput,
                "The range is past the end of the file.",
            )),
        }
    }

    fn missing(error: std::io::Error) -> S3Error {
        match error.kind() {
            ErrorKind::NotFound => S3Error::NoSuchUpload,
            _ => S3Error::from(error),
        }
    }

    fn work_name(number: u32) -> String {
        format!("{number:05}.work")
    }

    fn part_name(number: u32) -> String {
        format!("{number:05}.{}", Self::PART_ENDING)
    }

    fn digest_name(number: u32) -> String {
        format!("{number:05}.md5")
    }
}
