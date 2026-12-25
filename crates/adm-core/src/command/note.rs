//! What every report shares in its JSON form (`spec/04` 4, `D113`): places are objects, computed facts
//! are typed, and the text output builds its sentences from these fields.

use schemars::JsonSchema;
use serde::Serialize;

/// A place in an instance or another file: `{file, line?, column?}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Location {
    /// As shown: relative to the model root.
    pub file: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
}

impl Location {
    pub fn file(file: impl Into<String>) -> Self {
        Location { file: file.into(), line: None, column: None }
    }

    pub fn line(file: impl Into<String>, line: u32) -> Self {
        Location { file: file.into(), line: Some(line), column: None }
    }

    /// `file`, `file:line` or `file:line:column`, as the text output writes it.
    pub fn text(&self) -> String {
        match (self.line, self.column) {
            (Some(l), Some(c)) => format!("{}:{l}:{c}", self.file),
            (Some(l), None) => format!("{}:{l}", self.file),
            _ => self.file.clone(),
        }
    }
}

/// A computed fact a report adds to its result: the state behind a `→` line of the text output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Note {
    /// Declaration errors: instance checks did not run (`spec/03` 0).
    InstanceChecksSkipped,
    /// The declaration file holds nothing yet: there is nothing to check.
    NoModelDeclared,
    /// Declaration errors: values computed from instances are left out (`spec/03` 0).
    InstanceDataSkipped,
    /// References from this `external` Entity are not in the index.
    ExternalIncomingNotIndexed { entity: String },
    /// The target is `external`: its outgoing references are not known.
    ExternalOutgoingUnknown { entity: String },
    /// Instance data could not be read from an index (counts, references); the message says why.
    IndexUnavailable { message: String },
    /// A `SKILL.md` could not be read: its mentions are not shown.
    SkillUnreadable { path: String, message: String },
    /// An `external` Entity named in a search: adm does not read its store.
    ExternalNotSearched { entity: String },
    /// Outgoing references to an `external` Entity were omitted from `--related-to` search results.
    ExternalOutgoingNotListed { entity: String },
    /// Files, folders, or `jsonl` lines that could not be read or parsed were skipped.
    UnreadablePlaces { count: usize },
    /// Instances with invalid field values on a queried or referenced path were skipped.
    InvalidValues { count: usize },
    /// Instances left unmatched because a date comparison mixed offsets.
    IncomparableDates { count: usize },
    /// Files of another medium left in the Entity's default place after a medium change (`spec/04` 3.2).
    OldFilesRemain { place: String, single_file: bool },
    /// One or more `deprecated-*` declaration warnings appeared: point the agent at `adm guide upgrade`.
    DeprecatedDeclarations,
    /// `--pattern` contained `\|` and matched 0 instances (regex OR is `|`, not grep's `\|`).
    PatternEscapedOr,
}

impl Note {
    /// The text output's line, without the leading `→ `.
    pub fn text(&self) -> String {
        match self {
            Note::InstanceChecksSkipped => "instance checks skipped: declaration errors".into(),
            Note::NoModelDeclared => "no model declared yet · design the first one with the user: adm guide modeling".into(),
            Note::InstanceDataSkipped => "instance data skipped: declaration errors".into(),
            Note::ExternalIncomingNotIndexed { entity } => format!("incoming refs from external Entity {entity} are not indexed"),
            Note::ExternalOutgoingUnknown { entity } => format!("{entity} is external: its outgoing refs are not known"),
            Note::IndexUnavailable { message } => format!("instance data cannot be read: {message}"),
            Note::SkillUnreadable { path, message } => format!("{path} cannot be read: {message} · its mentions are not shown"),
            Note::ExternalNotSearched { entity } => format!("{entity} is external: use its Repository ops (adm model {entity})"),
            Note::ExternalOutgoingNotListed { entity } => {
                format!("outgoing refs to external Entity {entity} are not listed (external stores are not searched)")
            }
            Note::UnreadablePlaces { count } => {
                format!("{} skipped · run adm check", super::plural(*count, "unreadable place", "unreadable places"))
            }
            Note::InvalidValues { count } => {
                format!("{} skipped (invalid values) · run adm check", super::plural(*count, "instance", "instances"))
            }
            Note::IncomparableDates { count } => {
                format!("{} skipped (mixed date offsets)", super::plural(*count, "instance", "instances"))
            }
            Note::OldFilesRemain { place, single_file: false } => format!("old files remain: {place} · remove them, then run adm check"),
            Note::OldFilesRemain { place, single_file: true } => format!("old files remain: {place} · remove it, then run adm check"),
            Note::DeprecatedDeclarations => "deprecated declarations found · run adm guide upgrade".into(),
            Note::PatternEscapedOr => "pattern contains `\\|` (matches literal `|`): for OR, use `|` without backslash".into(),
        }
    }
}
