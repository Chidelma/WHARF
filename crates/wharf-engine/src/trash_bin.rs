use wharf_core::RelativePath;

use crate::CalendarDay;

pub struct TrashBin;

impl TrashBin {
    pub const FOLDER: &'static str = ".wharf-deleted";
    pub const KEEP_DAYS: i64 = 30;
    const SEPARATOR: char = '/';

    pub fn path_for(path: &RelativePath, day: &CalendarDay) -> Option<RelativePath> {
        let text = format!(
            "{}{}{}{}{}",
            Self::FOLDER,
            Self::SEPARATOR,
            day.text(),
            Self::SEPARATOR,
            path.as_str()
        );
        RelativePath::parse(&text).ok()
    }

    pub fn holds(path: &RelativePath) -> bool {
        path.segments().next() == Some(Self::FOLDER)
    }

    pub fn expired<'a>(
        paths: impl Iterator<Item = &'a RelativePath>,
        today: &CalendarDay,
        keep_days: i64,
    ) -> Vec<RelativePath> {
        paths
            .filter(|path| Self::is_expired(path, today, keep_days))
            .cloned()
            .collect()
    }

    fn is_expired(path: &RelativePath, today: &CalendarDay, keep_days: i64) -> bool {
        Self::day_of(path).is_some_and(|day| today.days_after(&day) > keep_days)
    }

    fn day_of(path: &RelativePath) -> Option<CalendarDay> {
        let mut segments = path.segments();
        segments.next().filter(|first| *first == Self::FOLDER)?;
        CalendarDay::parse(segments.next()?)
    }
}
