use std::io;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkipReason {
    Link,
    Special,
    NotUnicode,
    UnsafeName,
    Unreadable(String),
}

impl SkipReason {
    pub fn unreadable(error: &io::Error) -> Self {
        Self::Unreadable(error.to_string())
    }
}

impl std::fmt::Display for SkipReason {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Link => formatter.write_str("links are not synced"),
            Self::Special => formatter.write_str("only ordinary files are synced"),
            Self::NotUnicode => formatter.write_str("the name is not valid Unicode"),
            Self::UnsafeName => {
                formatter.write_str("the name has a backslash or another unsafe part")
            }
            Self::Unreadable(message) => write!(formatter, "it could not be read: {message}"),
        }
    }
}
