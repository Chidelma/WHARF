use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClashRule {
    #[default]
    Ask,
    Replace,
    KeepBoth,
    Skip,
}
