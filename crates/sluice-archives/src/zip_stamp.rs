use std::io::Read;

use jiff::civil;
use jiff::tz::TimeZone;
use zip::DateTime;
use zip::extra_fields::ExtraField;
use zip::read::ZipFile;

pub struct ZipStamp;

impl ZipStamp {
    const WINDOWS_TICKS_PER_SECOND: u64 = 10_000_000;
    const WINDOWS_TO_UNIX_SECONDS: u64 = 11_644_473_600;

    pub fn seconds<R: Read>(file: &ZipFile<'_, R>) -> Option<u64> {
        file.extra_data_fields()
            .find_map(Self::exact)
            .or_else(|| file.last_modified().and_then(Self::local))
    }

    fn exact(field: &ExtraField) -> Option<u64> {
        match field {
            ExtraField::ExtendedTimestamp(stamp) => stamp.mod_time().map(u64::from),
            ExtraField::Ntfs(stamp) => (stamp.mtime() / Self::WINDOWS_TICKS_PER_SECOND)
                .checked_sub(Self::WINDOWS_TO_UNIX_SECONDS),
            _ => None,
        }
    }

    fn local(time: DateTime) -> Option<u64> {
        let civil = civil::DateTime::new(
            i16::try_from(time.year()).ok()?,
            i8::try_from(time.month()).ok()?,
            i8::try_from(time.day()).ok()?,
            i8::try_from(time.hour()).ok()?,
            i8::try_from(time.minute()).ok()?,
            i8::try_from(time.second()).ok()?,
            0,
        )
        .ok()?;
        let stamp = TimeZone::system().to_timestamp(civil).ok()?;
        u64::try_from(stamp.as_second()).ok()
    }
}
