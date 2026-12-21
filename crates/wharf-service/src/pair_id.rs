use std::collections::BTreeSet;

pub struct PairId;

impl PairId {
    const PREFIX: &'static str = "pair-";

    pub fn next(taken: &BTreeSet<String>) -> String {
        (1..)
            .map(|number| format!("{}{number}", Self::PREFIX))
            .find(|candidate| Self::is_free(candidate, taken))
            .unwrap_or_default()
    }

    fn is_free(candidate: &String, taken: &BTreeSet<String>) -> bool {
        !taken.contains(candidate)
    }
}
