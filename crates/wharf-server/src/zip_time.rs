use std::time::SystemTime;

use zip::DateTime;

use crate::CivilTime;

pub struct ZipTime;

impl ZipTime {
    pub fn of(time: SystemTime) -> DateTime {
        let civil = CivilTime::of(time);
        DateTime::from_date_and_time(
            civil.year,
            civil.month,
            civil.day,
            civil.hour,
            civil.minute,
            civil.second,
        )
        .unwrap_or_default()
    }
}
