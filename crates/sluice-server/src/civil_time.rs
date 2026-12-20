use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivilTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl CivilTime {
    const SECONDS_PER_DAY: u64 = 86_400;
    const SECONDS_PER_HOUR: u64 = 3_600;
    const SECONDS_PER_MINUTE: u64 = 60;
    const DAYS_TO_ERA_START: i64 = 719_468;
    const DAYS_PER_ERA: i64 = 146_097;
    const DATE_LETTERS: usize = 8;
    const CLOCK_LETTERS: usize = 6;

    pub fn of(time: SystemTime) -> Self {
        let seconds = time
            .duration_since(UNIX_EPOCH)
            .map(|since| since.as_secs())
            .unwrap_or_default();
        let (year, month, day) = Self::civil_date(seconds / Self::SECONDS_PER_DAY);
        let clock = seconds % Self::SECONDS_PER_DAY;
        Self {
            year,
            month,
            day,
            hour: (clock / Self::SECONDS_PER_HOUR) as u8,
            minute: (clock % Self::SECONDS_PER_HOUR / Self::SECONDS_PER_MINUTE) as u8,
            second: (clock % Self::SECONDS_PER_MINUTE) as u8,
        }
    }

    pub fn iso(&self) -> String {
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.000Z",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }

    pub fn parse_compact(text: &str) -> Option<Self> {
        let (date, clock) = text.strip_suffix('Z')?.split_once('T')?;
        (date.len() == Self::DATE_LETTERS && clock.len() == Self::CLOCK_LETTERS).then_some(())?;
        Some(Self {
            year: date.get(..4)?.parse().ok()?,
            month: Self::within(date.get(4..6)?, 1, 12)?,
            day: Self::within(date.get(6..)?, 1, 31)?,
            hour: Self::within(clock.get(..2)?, 0, 23)?,
            minute: Self::within(clock.get(2..4)?, 0, 59)?,
            second: Self::within(clock.get(4..)?, 0, 60)?,
        })
    }

    pub fn seconds(&self) -> u64 {
        let clock = u64::from(self.hour) * Self::SECONDS_PER_HOUR
            + u64::from(self.minute) * Self::SECONDS_PER_MINUTE
            + u64::from(self.second);
        self.days() * Self::SECONDS_PER_DAY + clock
    }

    fn within(text: &str, least: u8, most: u8) -> Option<u8> {
        text.parse()
            .ok()
            .filter(|number| (least..=most).contains(number))
    }

    fn days(&self) -> u64 {
        let early = i64::from(self.month <= 2);
        let year = i64::from(self.year) - early;
        let month_index = i64::from(self.month) + 12 * early - 3;
        let day_of_year = (153 * month_index + 2) / 5 + i64::from(self.day) - 1;
        let days = 365 * year + year / 4 - year / 100 + year / 400 + day_of_year;
        u64::try_from(days - Self::DAYS_TO_ERA_START).unwrap_or_default()
    }

    fn civil_date(days: u64) -> (u16, u8, u8) {
        let shifted = days as i64 + Self::DAYS_TO_ERA_START;
        let era = shifted / Self::DAYS_PER_ERA;
        let day_of_era = shifted - era * Self::DAYS_PER_ERA;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_index = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_index + 2) / 5 + 1;
        let month = (month_index + 2) % 12 + 1;
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        (year as u16, month as u8, day as u8)
    }
}
