use crate::{CalendarDay, TrashBin};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassOptions {
    pub parallel_transfers: usize,
    pub allow_mass_delete: bool,
    pub delete_floor: usize,
    pub delete_percent: usize,
    pub today: CalendarDay,
    pub keep_deleted_days: i64,
}

impl PassOptions {
    const PARALLEL_TRANSFERS: usize = 4;
    const DELETE_FLOOR: usize = 20;
    const DELETE_PERCENT: usize = 50;
}

impl Default for PassOptions {
    fn default() -> Self {
        Self {
            parallel_transfers: Self::PARALLEL_TRANSFERS,
            allow_mass_delete: false,
            delete_floor: Self::DELETE_FLOOR,
            delete_percent: Self::DELETE_PERCENT,
            today: CalendarDay::today(),
            keep_deleted_days: TrashBin::KEEP_DAYS,
        }
    }
}
