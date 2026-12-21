use jiff::civil::DateTime;
use jiff::tz::TimeZone;

pub struct LocalTime;

impl LocalTime {
    pub fn seconds(date: (i32, u8, u8), time: (u8, u8, u8)) -> Option<u64> {
        let (year, month, day) = date;
        let (hour, minute, second) = time;
        let civil = DateTime::new(
            i16::try_from(year).ok()?,
            i8::try_from(month).ok()?,
            i8::try_from(day).ok()?,
            i8::try_from(hour).ok()?,
            i8::try_from(minute).ok()?,
            i8::try_from(second).ok()?,
            0,
        )
        .ok()?;
        let stamp = TimeZone::system().to_timestamp(civil).ok()?;
        u64::try_from(stamp.as_second()).ok()
    }
}
