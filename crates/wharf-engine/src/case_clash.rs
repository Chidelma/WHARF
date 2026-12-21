use std::collections::{BTreeMap, BTreeSet};

use wharf_core::RelativePath;

pub struct CaseClash;

impl CaseClash {
    pub fn find(paths: &BTreeSet<RelativePath>) -> BTreeSet<RelativePath> {
        let groups = Self::group_by_lowercase(paths);
        groups
            .into_values()
            .filter(|group| Self::is_clash(group))
            .flatten()
            .collect()
    }

    fn group_by_lowercase(paths: &BTreeSet<RelativePath>) -> BTreeMap<String, Vec<RelativePath>> {
        let mut groups: BTreeMap<String, Vec<RelativePath>> = BTreeMap::new();
        for path in paths {
            groups
                .entry(path.as_str().to_lowercase())
                .or_default()
                .push(path.clone());
        }
        groups
    }

    fn is_clash(group: &[RelativePath]) -> bool {
        group.len() > 1
    }
}
