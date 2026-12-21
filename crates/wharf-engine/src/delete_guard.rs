use wharf_core::SyncAction;

use crate::{EngineError, PassOptions, PassPlan};

pub struct DeleteGuard;

impl DeleteGuard {
    const PERCENT: usize = 100;

    pub fn check(plan: &PassPlan, total: usize, options: &PassOptions) -> Result<(), EngineError> {
        let count = plan.count(SyncAction::Trash);
        Self::refuse_when(Self::too_many(count, total, options), count, total)
    }

    fn too_many(count: usize, total: usize, options: &PassOptions) -> bool {
        !options.allow_mass_delete
            && count >= options.delete_floor
            && count * Self::PERCENT >= total * options.delete_percent
    }

    fn refuse_when(too_many: bool, count: usize, total: usize) -> Result<(), EngineError> {
        match too_many {
            true => Err(EngineError::TooManyDeletes { count, total }),
            false => Ok(()),
        }
    }
}
