use std::fs;
use std::path::PathBuf;

use axum::response::Response;
use sluice_files::DriveRoot;

use crate::{
    Clock, CompleteRequest, CopySource, MultipartStore, ObjectCall, PartId, PutDetails, S3Answers,
    S3Blocking, S3Body, S3Error, S3Key, S3Meta, S3WriteRoutes, SpaceHold, UploadInfo,
};

pub struct S3MultipartRoutes;

type Answer = Result<Response, S3Error>;

impl S3MultipartRoutes {
    const UPLOADS: &'static str = "uploads";
    const UPLOAD_ID: &'static str = "uploadId";
    const PART_NUMBER: &'static str = "partNumber";
    const STARTED: &'static str = "InitiateMultipartUploadResult";
    const COMPLETED: &'static str = "CompleteMultipartUploadResult";
    const PART_COPIED: &'static str = "CopyPartResult";

    pub async fn post(call: ObjectCall) -> Answer {
        match (call.has(Self::UPLOADS), call.has(Self::UPLOAD_ID)) {
            (true, _) => Self::start(call).await,
            (false, true) => Self::complete(call).await,
            (false, false) => Err(S3Error::NotImplemented),
        }
    }

    pub async fn part(call: ObjectCall) -> Answer {
        let root = call.writable_root()?;
        let part = Self::part_id(&call)?;
        Self::check_upload(&root, &part.upload, &call.key)?;
        match call.headers().contains_key(CopySource::HEADER) {
            true => Self::copy_part(call, root, part).await,
            false => Self::send_part(call, root, part).await,
        }
    }

    pub async fn abort(call: ObjectCall) -> Answer {
        let root = call.writable_root()?;
        let upload = call.text(Self::UPLOAD_ID);
        Self::check_upload(&root, &upload, &call.key)?;
        S3Blocking::run(move || MultipartStore::open(&root).abort(&upload)).await?;
        Ok(S3Answers::no_content())
    }

    async fn start(call: ObjectCall) -> Answer {
        let root = call.writable_root()?;
        S3Key::parse(&call.key)?;
        let info = UploadInfo {
            key: call.key.clone(),
            meta: S3Meta::from_headers(call.headers())?,
            started: Clock::now_seconds(),
        };
        let id = S3Blocking::run(move || {
            let store = MultipartStore::open(&root);
            store.drop_old(info.started);
            store.create(&info)
        })
        .await?;
        let fields = [
            ("Bucket", call.visit.place.bucket.as_str()),
            ("Key", call.key.as_str()),
            ("UploadId", id.as_str()),
        ];
        Ok(S3Answers::fields(Self::STARTED, &fields))
    }

    async fn send_part(call: ObjectCall, root: DriveRoot, part: PartId) -> Answer {
        let details = PutDetails::of(call.headers())?;
        let (room, length) = (call.visit.place.room(), details.length);
        let (opened_root, opened_part) = (root.clone(), part.clone());
        let (hold, file) = S3Blocking::run(move || {
            let length = room.check_length(length)?;
            let store = MultipartStore::open(&opened_root);
            room.check_file(store.size_beside(&opened_part)? + length)?;
            Ok((room.hold(length)?, store.part_file(&opened_part)?))
        })
        .await?;
        let file = S3Body::receive(file, &details, call.into_body()).await?;
        let etag =
            S3Blocking::run(move || MultipartStore::open(&root).save_part(&part, file, &details))
                .await?;
        hold.into_iter().for_each(SpaceHold::keep);
        Ok(S3Answers::with_etag(&etag))
    }

    async fn copy_part(call: ObjectCall, root: DriveRoot, part: PartId) -> Answer {
        let source: PathBuf = S3WriteRoutes::source_of(&call)?;
        let range = CopySource::range_of(call.headers())?;
        let details = PutDetails::default();
        let room = call.visit.place.room();
        let etag = S3Blocking::run(move || {
            let store = MultipartStore::open(&root);
            let whole = fs::metadata(&source)?.len();
            let bytes = range.map_or(whole, |(first, last)| (last - first).saturating_add(1));
            room.check_file(store.size_beside(&part)?.saturating_add(bytes))?;
            let hold = room.hold(bytes)?;
            let file = store.copy_part(&source, range, store.part_file(&part)?)?;
            let etag = store.save_part(&part, file, &details)?;
            hold.into_iter().for_each(SpaceHold::keep);
            Ok(etag)
        })
        .await?;
        Ok(S3Answers::copied(
            Self::PART_COPIED,
            &etag,
            std::time::SystemTime::now(),
        ))
    }

    async fn complete(call: ObjectCall) -> Answer {
        let root = call.writable_root()?;
        let upload = call.text(Self::UPLOAD_ID);
        Self::check_upload(&root, &upload, &call.key)?;
        let (bucket, key) = (call.visit.place.bucket.clone(), call.key.clone());
        let room = call.visit.place.room();
        let request = CompleteRequest::parse(&ObjectCall::xml_text(call.into_body().body).await?)?;
        let record = S3Blocking::run(move || {
            let store = MultipartStore::open(&root);
            room.check_file(store.size_of(&upload)?)?;
            store.complete(&upload, &request.parts)
        })
        .await?;
        let location = format!("/{bucket}/{key}");
        let fields = [
            ("Location", location.as_str()),
            ("Bucket", bucket.as_str()),
            ("Key", key.as_str()),
            ("ETag", record.etag.as_str()),
        ];
        Ok(S3Answers::fields(Self::COMPLETED, &fields))
    }

    fn part_id(call: &ObjectCall) -> Result<PartId, S3Error> {
        let number = call
            .text(Self::PART_NUMBER)
            .parse()
            .map_err(|_| S3Error::InvalidArgument(String::from("Part number must be a number.")))?;
        Ok(PartId {
            upload: call.text(Self::UPLOAD_ID),
            number,
        })
    }

    fn check_upload(root: &DriveRoot, upload: &str, key: &str) -> Result<(), S3Error> {
        let info = MultipartStore::open(root).info(upload)?;
        match info.key == key {
            true => Ok(()),
            false => Err(S3Error::NoSuchUpload),
        }
    }
}
