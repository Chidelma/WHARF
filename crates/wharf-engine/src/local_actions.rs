use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use md5::{Digest, Md5};

pub struct LocalActions;

impl LocalActions {
    const BUFFER_SIZE: usize = 256 * 1024;

    pub fn md5_hex(file: &Path) -> io::Result<String> {
        let mut reader = File::open(file)?;
        let mut hasher = Md5::new();
        let mut buffer = vec![0; Self::BUFFER_SIZE];
        let mut count = reader.read(&mut buffer)?;
        while count > 0 {
            hasher.update(&buffer[..count]);
            count = reader.read(&mut buffer)?;
        }
        Ok(Self::hex(&hasher.finalize()))
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}
