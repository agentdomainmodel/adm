//! What an address points at (`spec/03` 4.1·4.3).

/// What an address points at.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// A file instance, with its location.
    Found(crate::command::Location),
    Missing,
    /// An external store: only the address shape and Entity kind are checked by default.
    External,
    /// The upstream model cannot be used (missing or with declaration errors).
    Unavailable(String),
    /// Not followed: an upstream of an upstream (`spec/01` 6).
    Unchecked,
}
