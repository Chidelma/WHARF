use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use axum::body::Body;
use axum::response::Response;
use sluice_files::{DriveRoot, ItemName};

use crate::{
    Clock, CopyJob, CopySource, DeleteRequest, DriveFile, EmptyBody, ObjectCall, ObjectNotes,
    ObjectRecord, ObjectWriter, PutDetails, S3Answers, S3Blocking, S3Body, S3Deleter, S3Error,
    S3Etag, S3Folders, S3Key, S3MultipartRoutes, S3Xml, ServerState,
};

pub struct S3WriteRoutes;

type Answer = Result<Response, S3Error>;

impl S3WriteRoutes {
    const UNSUPPORTED: [&'static str; 6] = [
        "acl",
        "tagging",
        "legal-hold",
        "retention",
        "torrent",
        "attributes",
    ];
    const EMPTY_ETAG: &'static str = "\"d41d8cd98f00b204e9800998ecf8427e\"";
    const DIRECTIVE: &'static str = "x-amz-metadata-directive";
    const REPLACE: &'static str = "REPLACE";
    const COPY_RESULT: &'static str = "CopyObjectResult";
    const PART_NUMBER: &'static str = "partNumber";
    const UPLOAD_ID: &'static str = "uploadId";

    pub async fn put(call: ObjectCall) -> Answer {
        Self::supported(&call)?;
        call.end_lost_shares().await?;
        let part = call.has(Self::PART_NUMBER) && call.has(Self::UPLOAD_ID);
        let copy = call.headers().contains_key(CopySource::HEADER);
        let folder = S3Key::is_folder(&call.key);
        match (part, copy, folder) {
            (true, _, _) => S3MultipartRoutes::part(call).await,
            (false, true, _) => Self::copy(call).await,
            (false, false, true) => Self::make_folder(call).await,
            (false, false, false) => Self::put_object(call).await,
        }
    }

    pub async fn delete(call: ObjectCall) -> Answer {
        Self::supported(&call)?;
        match call.has(Self::UPLOAD_ID) {
            true => S3MultipartRoutes::abort(call).await,
            false => Self::delete_object(call).await,
        }
    }

    pub async fn delete_objects(state: &ServerState, bucket: &str, body: Body) -> Answer {
        let drive = state.catalog().writable_bucket(bucket)?;
        let root = DriveRoot::open(&drive.path)?;
        let request = DeleteRequest::parse(&ObjectCall::xml_text(body).await?)?;
        let now = Clock::now_seconds();
        let keeper = state.catalog().share_keeper();
        let xml = S3Blocking::run(move || {
            let xml = Self::deleted_xml(&root, &request, now);
            request.objects.iter().try_for_each(|target| {
                keeper.new_at(&drive.path.join(target.key.trim_matches('/')))
            })?;
            Ok(xml)
        })
        .await?;
        Ok(S3Answers::xml(xml))
    }

    async fn put_object(call: ObjectCall) -> Answer {
        let root = call.writable_root()?;
        let key = S3Key::parse(&call.key)?;
        let details = PutDetails::of(call.headers())?;
        let opened_root = root.clone();
        let writer = S3Blocking::run(move || ObjectWriter::open(&opened_root, &key)).await?;
        let writer = S3Body::receive(writer, &details, call.into_body()).await?;
        let now = Clock::now_seconds();
        let record = S3Blocking::run(move || writer.finish(&root, &details, now)).await?;
        Ok(S3Answers::with_etag(&record.etag))
    }

    async fn make_folder(call: ObjectCall) -> Answer {
        let root = call.writable_root()?;
        let key = S3Key::parse(&call.key)?;
        let details = PutDetails::of(call.headers())?;
        let body = S3Body::receive(EmptyBody::default(), &details, call.into_body()).await?;
        Self::check_empty(&body)?;
        S3Blocking::run(move || S3Folders::make(root.real(), &key.all_segments())).await?;
        Ok(S3Answers::with_etag(Self::EMPTY_ETAG))
    }

    async fn copy(call: ObjectCall) -> Answer {
        let source = Self::source_file(&call)?;
        let root = call.writable_root()?;
        let key = S3Key::parse(&call.key)?;
        let replace = Self::header(&call, Self::DIRECTIVE).eq_ignore_ascii_case(Self::REPLACE);
        let mut details = PutDetails::of(call.headers())?;
        details.content_md5 = None;
        details.length = None;
        let job = CopyJob {
            source,
            key,
            replace,
            details,
        };
        let now = Clock::now_seconds();
        let record = S3Blocking::run(move || Self::copy_now(&root, job, now)).await?;
        Ok(S3Answers::copied(
            Self::COPY_RESULT,
            &record.etag,
            Self::time_of(record.modified),
        ))
    }

    fn copy_now(root: &DriveRoot, job: CopyJob, now: u64) -> Result<ObjectRecord, S3Error> {
        let target = root.real().join(job.key.all_segments().join("/"));
        let same = fs::canonicalize(&target).is_ok_and(|real| real == job.source);
        match (same, job.replace) {
            (true, true) => Self::replace_meta(&job.source, job.details),
            (true, false) => Err(S3Error::InvalidRequest(String::from(
                "This copy request is not allowed because it copies an object to itself without changing its metadata.",
            ))),
            (false, _) => Self::copy_file(root, Self::with_source_meta(job), now),
        }
    }

    fn with_source_meta(mut job: CopyJob) -> CopyJob {
        if !job.replace {
            job.details.meta = ObjectNotes::read(&job.source)
                .map(|record| record.meta)
                .unwrap_or_default();
        }
        job
    }

    fn copy_file(root: &DriveRoot, job: CopyJob, now: u64) -> Result<ObjectRecord, S3Error> {
        let mut writer = ObjectWriter::open(root, &job.key)?;
        let copied = writer.copy_from(&job.source);
        let writer = Self::kept(writer, copied)?;
        writer.finish(root, &job.details, now)
    }

    fn kept(writer: ObjectWriter, copied: Result<(), S3Error>) -> Result<ObjectWriter, S3Error> {
        match copied {
            Ok(()) => Ok(writer),
            Err(error) => {
                writer.cancel();
                Err(error)
            }
        }
    }

    fn replace_meta(source: &Path, details: PutDetails) -> Result<ObjectRecord, S3Error> {
        let metadata = fs::metadata(source)?;
        let record = ObjectRecord::of(&metadata, S3Etag::of(source, &metadata), details.meta);
        ObjectNotes::write(source, &record)?;
        Ok(record)
    }

    fn source_file(call: &ObjectCall) -> Result<PathBuf, S3Error> {
        let source = CopySource::of(call.headers()).unwrap_or(Err(S3Error::InvalidRequest(
            String::from("The copy source is missing."),
        )))?;
        Self::visible(&source.key)?;
        let drive = call.readable(&source.bucket)?;
        let file = DriveFile::resolve(&drive.path, &source.key)?;
        Ok(fs::canonicalize(file)?)
    }

    pub fn source_of(call: &ObjectCall) -> Result<PathBuf, S3Error> {
        Self::source_file(call)
    }

    async fn delete_object(call: ObjectCall) -> Answer {
        let root = call.writable_root()?;
        let key = call.key.clone();
        let now = Clock::now_seconds();
        S3Blocking::run(move || S3Deleter::delete(&root, &key, now)).await?;
        call.end_lost_shares().await?;
        Ok(S3Answers::no_content())
    }

    fn deleted_xml(root: &DriveRoot, request: &DeleteRequest, now: u64) -> String {
        let mut xml = S3Xml::document();
        xml.open_root("DeleteResult");
        for target in &request.objects {
            let result = S3Deleter::delete(root, &target.key, now);
            Self::write_result(&mut xml, &target.key, result, request.quiet);
        }
        xml.close("DeleteResult");
        xml.finish()
    }

    fn write_result(xml: &mut S3Xml, key: &str, result: Result<(), S3Error>, quiet: bool) {
        match (result, quiet) {
            (Ok(()), true) => {}
            (Ok(()), false) => {
                xml.open("Deleted");
                xml.text("Key", key);
                xml.close("Deleted");
            }
            (Err(error), _) => {
                xml.open("Error");
                xml.text("Key", key);
                xml.text("Code", error.code());
                xml.text("Message", &error.to_string());
                xml.close("Error");
            }
        }
    }

    fn check_empty(body: &EmptyBody) -> Result<(), S3Error> {
        match crate::ByteSink::count(body) {
            0 => Ok(()),
            _ => Err(S3Error::InvalidArgument(String::from(
                "A key that ends with / names a folder and must have no content.",
            ))),
        }
    }

    fn visible(key: &str) -> Result<(), S3Error> {
        match key.split('/').any(ItemName::is_hidden_from_apps) {
            true => Err(S3Error::NoSuchKey),
            false => Ok(()),
        }
    }

    fn supported(call: &ObjectCall) -> Result<(), S3Error> {
        match Self::UNSUPPORTED.iter().any(|name| call.has(name)) {
            true => Err(S3Error::NotImplemented),
            false => Ok(()),
        }
    }

    fn header(call: &ObjectCall, name: &str) -> String {
        call.headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_string()
    }

    fn time_of(nanos: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + std::time::Duration::from_nanos(nanos)
    }
}
