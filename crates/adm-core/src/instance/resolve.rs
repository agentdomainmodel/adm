//! What an address points at.

/// What an address points at.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// A file instance, with its location.
    Found(crate::command::Location),
    Missing,
    /// An external store: only the address shape and Entity kind are checked by default.
    External,
}
