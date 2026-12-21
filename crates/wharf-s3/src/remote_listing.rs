use std::collections::BTreeMap;

use wharf_core::{RelativePath, RemoteObject};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RemoteListing {
    pub objects: BTreeMap<RelativePath, RemoteObject>,
    pub skipped: Vec<String>,
}

impl RemoteListing {
    pub fn add(&mut self, key: &str, path: Option<RelativePath>, object: RemoteObject) {
        match path {
            Some(path) => {
                self.objects.insert(path, object);
            }
            None => self.skipped.push(key.to_string()),
        }
    }

    pub fn paths_without_tags(&self) -> Vec<RelativePath> {
        self.objects
            .iter()
            .filter(|(_, object)| object.etag.is_empty())
            .map(|(path, _)| path.clone())
            .collect()
    }

    pub fn replace(&mut self, path: RelativePath, object: Option<RemoteObject>) {
        match object {
            Some(object) => {
                self.objects.insert(path, object);
            }
            None => {
                self.objects.remove(&path);
            }
        }
    }
}
