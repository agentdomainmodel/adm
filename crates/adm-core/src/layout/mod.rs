//! Where instances live: places, addresses and names (`spec/02` 1·2).

pub mod closed;

use crate::model::ir;
use std::path::{Path, PathBuf};

/// Normalize a model-root relative path. Errors name why it is not allowed.
pub fn normalize_rel(p: &str) -> Result<String, String> {
    if p.starts_with('/') || p.starts_with('~') {
        return Err("an absolute path is not allowed: write a path relative to the model root".into());
    }
    let mut parts: Vec<&str> = Vec::new();
    for c in p.split('/') {
        match c {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err("the path leaves the model root".into());
                }
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        return Err("the path points at the model root itself".into());
    }
    Ok(parts.join("/"))
}

/// Expand a leading `~/` or a lone `~` with `home`.
pub fn expand_home(p: &str, home: Option<&Path>) -> PathBuf {
    match (p, home) {
        ("~", Some(h)) => h.to_path_buf(),
        (s, Some(h)) if s.starts_with("~/") => h.join(&s[2..]),
        (s, _) => PathBuf::from(s),
    }
}

/// Lexically clean an absolute path (`a/./b/../c` → `a/c`) without touching the disk.
pub fn clean(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Default instance place of a root Entity (`spec/02` 1.1).
pub fn default_place(entity: &str, medium: &str) -> String {
    match medium {
        "jsonl" => format!("adm_instances/{entity}.jsonl"),
        _ => format!("adm_instances/{entity}"),
    }
}

/// Resolved instance place of a root Entity with a file medium, relative to the model root.
pub fn place(entity: &ir::Entity) -> Option<String> {
    entity.repository.as_ref()?.resolved_path.clone()
}

/// The attachment folder base of a `jsonl` file: the path without `.jsonl` (`spec/02` 1.4).
pub fn jsonl_attachment_base(place: &str) -> String {
    place.strip_suffix(".jsonl").unwrap_or(place).to_string()
}

/// Instance names: lowercase kebab-case (`spec/02` 2.1).
pub fn is_instance_name(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// An address: `<Entity>/<id>` or `<alias>.<Entity>/<id>`, split at the first `/` (`spec/02` 2.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Address {
    pub alias: Option<String>,
    pub entity: String,
    pub id: String,
}

impl Address {
    pub fn parse(s: &str) -> Option<Address> {
        let (head, id) = s.split_once('/')?;
        if id.is_empty() {
            return None;
        }
        let (alias, entity) = match head.split_once('.') {
            Some((a, e)) => (Some(a.to_string()), e.to_string()),
            None => (None, head.to_string()),
        };
        if !crate::syntax::is_name(&entity) || alias.as_deref().is_some_and(|a| !crate::syntax::is_name(a)) {
            return None;
        }
        Some(Address { alias, entity, id: id.to_string() })
    }

    /// The Entity part as written: `Trip` or `home.Email`.
    pub fn qualified_entity(&self) -> String {
        match &self.alias {
            Some(a) => format!("{a}.{}", self.entity),
            None => self.entity.clone(),
        }
    }
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.qualified_entity(), self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize() {
        assert_eq!(normalize_rel("./data/obs.jsonl").as_deref(), Ok("data/obs.jsonl"));
        assert_eq!(normalize_rel("a/../b").as_deref(), Ok("b"));
        assert!(normalize_rel("../x").is_err());
        assert!(normalize_rel("/x").is_err());
        assert!(normalize_rel("~/x").is_err());
    }

    #[test]
    fn names() {
        assert!(is_instance_name("osaka-2026"));
        assert!(is_instance_name("1"));
        for bad in ["Osaka", "a--b", "-a", "a-", "a_b", ""] {
            assert!(!is_instance_name(bad), "{bad}");
        }
    }

    #[test]
    fn addresses() {
        let a = Address::parse("Receipt/2026/05-hotel.pdf").expect("addr");
        assert_eq!(a.id, "2026/05-hotel.pdf");
        let b = Address::parse("home.Email/abc@x").expect("addr");
        assert_eq!(b.alias.as_deref(), Some("home"));
        assert!(Address::parse("Trip/").is_none());
        assert!(Address::parse("Trip").is_none());
    }
}

/// Whether an I/O error says the path is not there: not found, or a parent that is not a folder.
/// Any other error is a failure to read, reported as such (`D117`).
pub fn absent(e: &std::io::Error) -> bool {
    matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory)
}
