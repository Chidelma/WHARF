use serde::Serialize;

use crate::MirrorView;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MirrorList {
    pub mirrors: Vec<MirrorView>,
}
