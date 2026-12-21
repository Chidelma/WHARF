use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CalendarDay {
    days: i64,
}

impl CalendarDay {
    const SECONDS_PER_DAY: u64 = 86_400;
    const DAYS_PER_ERA: i64 = 146_097;
    const YEARS_PER_ERA: i64 = 400;
    const EPOCH_SHIFT: i64 = 719_468;
    const MARCH_BASED_MONTHS: i64 = 153;
    const SEPARATOR: char = '-';

    pub fn from_days(days: i64) -> Self {
        Self { days }
    }

    pub fn today() -> Self {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self::from_days(i64::try_from(seconds / Self::SECONDS_PER_DAY).unwrap_or_default())
    }

    pub fn parse(text: &str) -> Option<Self> {
        let numbers = Self::numbers(text)?;
        let day = Self::from_numbers(&numbers)?;
        Self::same_text(day, text)
    }

    pub fn days(&self) -> i64 {
        self.days
    }

    pub fn days_after(&self, earlier: &Self) -> i64 {
        self.days - earlier.days
    }

    pub fn text(&self) -> String {
        let (year, month, day) = self.date();
        format!("{year:04}-{month:02}-{day:02}")
    }

    fn numbers(text: &str) -> Option<Vec<i64>> {
        text.split(Self::SEPARATOR)
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()
    }

    fn from_numbers(numbers: &[i64]) -> Option<Self> {
        let [year, month, day] = numbers else {
            return None;
        };
        Some(Self::from_date(*year, *month, *day))
    }

    fn same_text(day: Self, text: &str) -> Option<Self> {
        (day.text() == text).then_some(day)
    }

    fn from_date(year: i64, month: i64, day: i64) -> Self {
        let year = year - i64::from(month <= 2);
        let era = year.div_euclid(Self::YEARS_PER_ERA);
        let year_of_era = year - era * Self::YEARS_PER_ERA;
        let shifted_month = (month + 9) % 12;
        let day_of_year = (Self::MARCH_BASED_MONTHS * shifted_month + 2) / 5 + day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        Self::from_days(era * Self::DAYS_PER_ERA + day_of_era - Self::EPOCH_SHIFT)
    }

    fn date(&self) -> (i64, i64, i64) {
        let shifted = self.days + Self::EPOCH_SHIFT;
        let era = shifted.div_euclid(Self::DAYS_PER_ERA);
        let day_of_era = shifted - era * Self::DAYS_PER_ERA;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / Self::MARCH_BASED_MONTHS;
        let day = day_of_year - (Self::MARCH_BASED_MONTHS * shifted_month + 2) / 5 + 1;
        let month = (shifted_month + 2) % 12 + 1;
        let year = year_of_era + era * Self::YEARS_PER_ERA + i64::from(month <= 2);
        (year, month, day)
    }
}
