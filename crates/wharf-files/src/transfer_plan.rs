use std::path::{Path, PathBuf};

use crate::{ClashRule, FileError, FreeName, ItemPath, TransferStep};

pub struct TransferPlan {
    pub folder: PathBuf,
    pub steps: Vec<TransferStep>,
}

impl TransferPlan {
    pub fn make(
        sources: Vec<ItemPath>,
        folder: PathBuf,
        rule: ClashRule,
    ) -> Result<Self, FileError> {
        sources
            .iter()
            .try_for_each(|source| Self::check_place(source, &folder, rule))?;
        Self::check_clashes(&sources, &folder, rule)?;
        let steps = sources.into_iter().fold(Vec::new(), |steps, source| {
            Self::with_step(steps, source, &folder, rule)
        });
        Ok(Self { folder, steps })
    }

    fn check_place(source: &ItemPath, folder: &Path, rule: ClashRule) -> Result<(), FileError> {
        Self::check_not_inside(source, folder)?;
        Self::check_not_replaced(source, folder, rule)
    }

    fn check_not_inside(source: &ItemPath, folder: &Path) -> Result<(), FileError> {
        match folder.starts_with(source.full()) {
            true => Err(FileError::IntoItself),
            false => Ok(()),
        }
    }

    fn check_not_replaced(
        source: &ItemPath,
        folder: &Path,
        rule: ClashRule,
    ) -> Result<(), FileError> {
        let replaced = rule == ClashRule::Replace;
        match replaced && source.parent.starts_with(folder.join(&source.name)) {
            true => Err(FileError::HoldsItem),
            false => Ok(()),
        }
    }

    fn check_clashes(
        sources: &[ItemPath],
        folder: &Path,
        rule: ClashRule,
    ) -> Result<(), FileError> {
        let names: Vec<String> = sources
            .iter()
            .enumerate()
            .filter(|(index, source)| Self::clashes(source, folder, &sources[..*index]))
            .map(|(_, source)| source.name.clone())
            .collect();
        Self::refuse_when(rule == ClashRule::Ask && !names.is_empty(), names)
    }

    fn refuse_when(refuse: bool, names: Vec<String>) -> Result<(), FileError> {
        match refuse {
            true => Err(FileError::Clash { names }),
            false => Ok(()),
        }
    }

    fn clashes(source: &ItemPath, folder: &Path, earlier: &[ItemPath]) -> bool {
        let same_name = earlier.iter().any(|other| other.name == source.name);
        same_name || Self::on_disk(folder, &source.name)
    }

    fn on_disk(folder: &Path, name: &str) -> bool {
        folder.join(name).symlink_metadata().is_ok()
    }

    fn with_step(
        mut steps: Vec<TransferStep>,
        source: ItemPath,
        folder: &Path,
        rule: ClashRule,
    ) -> Vec<TransferStep> {
        let taken =
            |name: &str| Self::on_disk(folder, name) || steps.iter().any(|step| step.name == name);
        let name = Self::name_for(&source.name, rule, &taken);
        steps.extend(name.map(|name| TransferStep {
            source,
            name,
            replaces: rule == ClashRule::Replace,
        }));
        steps
    }

    fn name_for(name: &str, rule: ClashRule, taken: &dyn Fn(&str) -> bool) -> Option<String> {
        match (taken(name), rule) {
            (true, ClashRule::Skip) => None,
            (true, ClashRule::KeepBoth) => FreeName::candidates(name).find(|free| !taken(free)),
            _ => Some(name.to_string()),
        }
    }
}
