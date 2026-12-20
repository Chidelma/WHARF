use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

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
        let id = self
            .at(place)
            .map_or_else(Self::fresh_id, |share| share.id.clone());
        let people = people
            .iter()
            .map(|(name, level)| (AccountName::key(name), *level))
            .filter(|(name, _)| *name != place.owner)
            .collect();
        self.shares.retain(|share| share.place != *place);
        self.shares.push(Share {
            id,
            place: place.clone(),
            everyone,
            people,
        });
        self.drop_closed();
    }

    pub fn at(&self, place: &SharePlace) -> Option<&Share> {
        self.shares.iter().find(|share| share.place == *place)
    }

    pub fn share(&self, id: &str) -> Option<&Share> {
        self.shares.iter().find(|share| share.id == id)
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

    pub fn moved(&mut self, from: &SharePlace, to: &SharePlace) {
        self.shares.iter_mut().for_each(|share| {
            let place = share.place.moved(from, to);
            share.place = place.unwrap_or_else(|| share.place.clone());
        });
    }

    pub fn gone(&mut self, place: &SharePlace) {
        self.shares.retain(|share| !place.holds(&share.place));
    }

    pub fn forget(&mut self, name: &str) {
        let name = AccountName::key(name);
        self.shares.retain(|share| share.place.owner != name);
        self.shares.iter_mut().for_each(|share| {
            share.people.remove(&name);
        });
        self.drop_closed();
    }

    fn drop_closed(&mut self) {
        self.shares.retain(Share::is_open);
    }

    fn fresh_id() -> String {
        uuid::Uuid::new_v4().simple().to_string()
    }
}
