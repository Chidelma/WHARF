use wharf_s3::RemoteError;

pub struct RemoteProblem;

impl RemoteProblem {
    const UNREACHABLE: &'static str = "Wharf could not reach the endpoint. Check the address and that the storage service is running";
    const WRONG_KEYS: &'static str = "The storage service did not accept the keys. Check the access key ID and the secret access key";
    const NOT_ALLOWED: &'static str = "The keys work, but they are not allowed to use this bucket";
    const NAME_TAKEN: &'static str =
        "Another account already uses this bucket name. Choose another name";
    const KEYS_OR_ACCESS: &'static str = "The storage service did not accept the keys, or they may not use this bucket. Check the access key ID and the secret access key";
    const OTHER_REGION: &'static str = "The bucket is in another region. Enter the bucket's region";
    const OTHER: &'static str =
        "The storage service refused the request. The server log has the details";
    const SIGNS: [(&'static str, &'static str); 10] = [
        ("dispatch failure", Self::UNREACHABLE),
        ("timed out", Self::UNREACHABLE),
        ("InvalidAccessKeyId", Self::WRONG_KEYS),
        ("SignatureDoesNotMatch", Self::WRONG_KEYS),
        ("AccessDenied", Self::NOT_ALLOWED),
        ("BucketAlreadyExists", Self::NAME_TAKEN),
        ("InvalidBucketName", Self::NAME_TAKEN),
        ("PermanentRedirect", Self::OTHER_REGION),
        ("StatusCode(301)", Self::OTHER_REGION),
        ("StatusCode(403)", Self::KEYS_OR_ACCESS),
    ];

    pub fn sentence(error: &RemoteError) -> String {
        let text = error.to_string();
        eprintln!("wharf-server: bucket error: {text}");
        Self::match_of(&text).to_string()
    }

    fn match_of(text: &str) -> &'static str {
        Self::SIGNS
            .iter()
            .find(|(sign, _)| text.contains(sign))
            .map_or(Self::OTHER, |(_, sentence)| sentence)
    }
}
