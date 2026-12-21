use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PathError {
    #[error("the path \"{path}\" has a character Wharf does not allow (a backslash or a null)")]
    ForbiddenCharacter { path: String },
    #[error("the path \"{path}\" has an empty, \".\" or \"..\" part")]
    BadSegment { path: String },
}
