use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sluice_files::FreeName;

use crate::{AccountName, Share, ShareLevel, SharePlace};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareBook {
    #[serde(default)]
    pub shares: Vec<Share>,
}

impl ShareBook {
    pub fn set(
        &mut self,
        place: &SharePlace,
        everyone: Option<ShareLevel>,
        people: &BTreeMap<String, ShareLevel>,
    ) {
        let known = self
            .at(place)
            .map(|share| (share.id.clone(), share.label.clone()));
        let (id, label) = known.unwrap_or_else(|| (Self::fresh_id(), self.free_label(place)));
        let people = people
            .iter()
            .map(|(name, level)| (AccountName::key(name), *level))
            .filter(|(name, _)| *name != place.owner)
            .collect();
        self.shares.retain(|share| share.place != *place);
        self.shares.push(Share {
            id,
            label,
            place: place.clone(),
            everyone,
            people,
        });
        self.drop_closed();
    }

    pub fn at(&self, place: &SharePlace) -> Option<&Share> {
        self.shares.iter().find(|share| share.place == *place)
    }

    pub fn inside(&self, folder: &SharePlace) -> Vec<Share> {
        self.shares
            .iter()
            .filter(|share| folder.holds_directly(&share.place))
            .cloned()
            .collect()
    }

    pub fn shared_with(&self, name: &str, drive: &str) -> Vec<Share> {
        let name = AccountName::key(name);
        self.shares
            .iter()
            .filter(|share| share.place.drive == drive && share.place.owner != name)
            .filter(|share| share.level_for(&name).is_some())
            .cloned()
            .collect()
    }

    pub fn make_way(&mut self, from: Option<&SharePlace>, to: &SharePlace) {
        self.shares.retain(|share| {
            let comes_along = from.is_some_and(|from| from.holds(&share.place));
            comes_along || !to.may_hold(&share.place)
        });
    }

    pub fn moved(&mut self, from: &SharePlace, to: &SharePlace) {
        self.make_way(Some(from), to);
        self.make_way(Some(from), from);
        let label = self.free_label(to);
        self.shares.iter_mut().for_each(|share| {
            let label = (share.place == *from).then(|| label.clone());
            let place = share.place.moved(from, to);
            share.label = label
                .filter(|_| from.name() != to.name() || from.drive != to.drive)
                .unwrap_or_else(|| share.label.clone());
            share.place = place.unwrap_or_else(|| share.place.clone());
        });
    }

    pub fn gone(&mut self, place: &SharePlace) {
        self.shares.retain(|share| !place.may_hold(&share.place));
    }

    pub fn close_drive(&mut self, drive: &str) {
        self.shares.retain(|share| share.place.drive != drive);
    }

    pub fn forget(&mut self, name: &str) {
        let name = AccountName::key(name);
        self.shares.retain(|share| share.place.owner != name);
        self.shares.iter_mut().for_each(|share| {
            share.people.remove(&name);
        });
        self.drop_closed();
    }

    fn free_label(&self, place: &SharePlace) -> String {
        let name = place.name();
        std::iter::once(name.to_string())
            .chain(FreeName::candidates(name))
            .find(|label| !self.is_taken(&place.drive, label))
            .unwrap_or_default()
    }

    fn is_taken(&self, drive: &str, label: &str) -> bool {
        self.shares
            .iter()
            .any(|share| share.place.drive == drive && share.label == label)
    }

    fn drop_closed(&mut self) {
        self.shares.retain(Share::is_open);
    }

    fn fresh_id() -> String {
        uuid::Uuid::new_v4().simple().to_string()
    }
}
