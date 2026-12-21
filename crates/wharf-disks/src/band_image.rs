use std::fs::File;
use std::io::{self, ErrorKind, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use plist::Value;

use crate::DiskImage;

pub struct BandImage {
    folder: PathBuf,
    size: u64,
    band_bytes: u64,
}

impl BandImage {
    const LIST: &'static str = "Info.plist";
    const BANDS: &'static str = "bands";
    const KEY: &'static str = "token";
    const SIZE: &'static str = "size";
    const BAND_SIZE: &'static str = "band-size";

    pub fn is_locked(path: &Path) -> bool {
        path.join(Self::KEY)
            .metadata()
            .is_ok_and(|token| token.len() > 0)
    }

    pub fn open(path: &Path) -> io::Result<Self> {
        let list = Value::from_file(path.join(Self::LIST)).map_err(io::Error::other)?;
        Ok(Self {
            folder: path.join(Self::BANDS),
            size: Self::number(&list, Self::SIZE)?,
            band_bytes: Self::number(&list, Self::BAND_SIZE)?,
        })
    }

    fn number(list: &Value, key: &str) -> io::Result<u64> {
        list.as_dictionary()
            .and_then(|list| list.get(key))
            .and_then(Value::as_unsigned_integer)
            .filter(|number| *number > 0)
            .ok_or(io::Error::other("the settings of this disk are damaged"))
    }

    fn read_band(&self, band: u64, within: u64, out: &mut [u8]) -> io::Result<usize> {
        let opened = File::open(self.folder.join(format!("{band:x}")));
        match opened {
            Ok(mut file) => {
                file.seek(SeekFrom::Start(within))?;
                file.read(out)
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(0),
            Err(error) => Err(error),
        }
    }
}

impl DiskImage for BandImage {
    fn size(&self) -> u64 {
        self.size
    }

    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> io::Result<usize> {
        let within = offset % self.band_bytes;
        let wanted = (self.band_bytes - within).min(out.len() as u64) as usize;
        let count = self.read_band(offset / self.band_bytes, within, &mut out[..wanted])?;
        let filled = [wanted, count][usize::from(count > 0)];
        out[count..filled].fill(0);
        Ok(filled)
    }
}
