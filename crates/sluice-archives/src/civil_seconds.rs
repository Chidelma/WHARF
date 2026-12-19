pub struct CivilSeconds;

impl CivilSeconds {
    const SECONDS_PER_DAY: i64 = 86_400;
    const DAYS_TO_ERA_START: i64 = 719_468;
    const DAYS_PER_ERA: i64 = 146_097;
    const YEARS_PER_ERA: i64 = 400;

    pub fn of(date: (i64, i64, i64), time: (i64, i64, i64)) -> Option<u64> {
        let (hour, minute, second) = time;
        let clock = (hour * 60 + minute) * 60 + second;
        u64::try_from(Self::days(date) * Self::SECONDS_PER_DAY + clock).ok()
    }

    fn days((year, month, day): (i64, i64, i64)) -> i64 {
        let shifted_year = year - i64::from(month <= 2);
        let era = shifted_year.div_euclid(Self::YEARS_PER_ERA);
        let year_of_era = shifted_year - era * Self::YEARS_PER_ERA;
        let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * Self::DAYS_PER_ERA + day_of_era - Self::DAYS_TO_ERA_START
    }
}
