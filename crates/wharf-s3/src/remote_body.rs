use aws_sdk_s3::primitives::ByteStream;

#[derive(Debug)]
pub struct RemoteBody {
    pub length: u64,
    pub content_range: Option<String>,
    pub body: ByteStream,
}
