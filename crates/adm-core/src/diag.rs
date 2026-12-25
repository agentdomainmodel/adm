//! Diagnostics: one problem with a stable code and a source position (`spec/04` 2.5).

use schemars::JsonSchema;
use serde::Serialize;

/// How bad a diagnostic is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// One problem found in a declaration, a closed place or an instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Diagnostic {
    pub severity: Severity,
    /// Stable kebab-case code (see [`codes`]).
    pub code: String,
    /// File as shown to the user: relative to the model root.
    pub file: String,
    pub line: u32,
    #[serde(rename = "column", skip_serializing_if = "Option::is_none")]
    pub col: Option<u32>,
    pub message: String,
}

impl Diagnostic {
    pub fn error(code: &str, file: impl Into<String>, line: u32, col: Option<u32>, message: impl Into<String>) -> Self {
        Diagnostic { severity: Severity::Error, code: code.to_string(), file: file.into(), line, col, message: message.into() }
    }

    pub fn warning(code: &str, file: impl Into<String>, line: u32, col: Option<u32>, message: impl Into<String>) -> Self {
        Diagnostic { severity: Severity::Warning, code: code.to_string(), file: file.into(), line, col, message: message.into() }
    }

    /// A deprecation warning (`deprecated-*`): never blocks checking, and signals `adm guide upgrade`.
    pub fn deprecated(code: &str, file: impl Into<String>, line: u32, col: Option<u32>, message: impl Into<String>) -> Self {
        debug_assert!(
            code.starts_with(codes::DEPRECATED_PREFIX),
            "deprecation diagnostic code `{code}` must start with `{}`",
            codes::DEPRECATED_PREFIX
        );
        Self::warning(code, file, line, col, message)
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    pub fn is_deprecation(&self) -> bool {
        self.severity == Severity::Warning && self.code.starts_with(codes::DEPRECATED_PREFIX)
    }

    /// `<file>:<line>[:<col>]`
    pub fn location(&self) -> String {
        match self.col {
            Some(c) => format!("{}:{}:{}", self.file, self.line, c),
            None => format!("{}:{}", self.file, self.line),
        }
    }

    /// `error|warning <file>:<line>[:<col>] <code> <message>` (`spec/04` 2.5).
    pub fn line_text(&self) -> String {
        format!("{} {} {} {}", self.severity.as_str(), self.location(), self.code, self.message)
    }
}

/// Stable diagnostic codes. Scripts filter on these; tests pin each one.
pub mod codes {
    /// Prefix shared by every deprecation warning (`deprecated-*`), used to surface upgrade signposts.
    pub const DEPRECATED_PREFIX: &str = "deprecated-";

    // Layer 1: declarations (`spec/03` 4.1).
    pub const SYNTAX_ERROR: &str = "syntax-error";
    pub const TEXT_LEADING_QUOTE: &str = "text-leading-quote";
    pub const ACTIVITY_DESCRIPTION_LONG: &str = "activity-description-long";
    pub const SLOT_MISSING: &str = "slot-missing";
    pub const SLOT_DUPLICATE: &str = "slot-duplicate";
    pub const SLOT_CONFLICT: &str = "slot-conflict";
    pub const ROOT_ONLY_ITEM: &str = "root-only-item";
    pub const NAME_DUPLICATE: &str = "name-duplicate";
    pub const RESERVED_KEY: &str = "reserved-key";
    pub const REF_TARGET_UNKNOWN: &str = "ref-target-unknown";
    pub const REF_TARGET_NOT_ROOT: &str = "ref-target-not-root";
    pub const REF_CYCLE: &str = "ref-cycle";
    pub const PATH_INVALID: &str = "path-invalid";
    pub const PATH_OVERLAP: &str = "path-overlap";
    pub const BODY_INVALID: &str = "body-invalid";
    pub const SKILL_INVALID: &str = "skill-invalid";
    pub const RUN_COMMAND_MISSING: &str = "run-command-missing";
    pub const WHERE_INVALID: &str = "where-invalid";
    // Layer 1: removed v0.1 declarations (`adm 0.2` transition diagnostics).
    pub const REMOVED_UPSTREAM: &str = "removed-upstream";
    pub const REMOVED_USE: &str = "removed-use";
    pub const REMOVED_SHARED_POLICY: &str = "removed-shared-policy";
    pub const REMOVED_CROSS_MODEL_REF: &str = "removed-cross-model-ref";
    // Layer 2: closed places (`spec/03` 4.1, `spec/02` 1.3).
    pub const UNDECLARED_ENTRY: &str = "undeclared-entry";
    pub const ORPHAN_ATTACHMENT: &str = "orphan-attachment";
    pub const STALE_IMPORT: &str = "stale-import";
    // Layer 3: instances (`spec/03` 4.1, `spec/02` 3).
    pub const PARSE_ERROR: &str = "parse-error";
    pub const DUPLICATE_KEY: &str = "duplicate-key";
    pub const MARKDOWN_STRUCTURE: &str = "markdown-structure";
    pub const ID_INVALID: &str = "id-invalid";
    pub const ID_DUPLICATE: &str = "id-duplicate";
    /// `adm import`: the id is already used (no overwriting, `spec/04` 3.2).
    pub const ID_EXISTS: &str = "id-exists";
    /// `adm import`: the value cannot be written in the Entity's medium without changing.
    pub const MEDIUM_UNFIT: &str = "medium-unfit";
    pub const UNDECLARED_KEY: &str = "undeclared-key";
    pub const REQUIRED_MISSING: &str = "required-missing";
    pub const TYPE_MISMATCH: &str = "type-mismatch";
    pub const CHOICE_UNKNOWN: &str = "choice-unknown";
    pub const REF_INVALID: &str = "ref-invalid";
    pub const REF_MISSING: &str = "ref-missing";
    // External stores (`spec/03` 4.3).
    pub const EXTERNAL_GET_FAILED: &str = "external-get-failed";
    pub const EXTERNAL_GET_SKIPPED: &str = "external-get-skipped";
    // `.admaware` awareness list (`v0.2`, warning-only).
    pub const AWARENESS_SYNTAX: &str = "awareness-syntax";
    pub const AWARENESS_MODEL_INVALID: &str = "awareness-model-invalid";
    pub const AWARENESS_TARGET_INVALID: &str = "awareness-target-invalid";
    pub const AWARENESS_DUPLICATE: &str = "awareness-duplicate";

    /// Every stable code, in the order above.
    pub const ALL: &[&str] = &[
        SYNTAX_ERROR,
        TEXT_LEADING_QUOTE,
        ACTIVITY_DESCRIPTION_LONG,
        SLOT_MISSING,
        SLOT_DUPLICATE,
        SLOT_CONFLICT,
        ROOT_ONLY_ITEM,
        NAME_DUPLICATE,
        RESERVED_KEY,
        REF_TARGET_UNKNOWN,
        REF_TARGET_NOT_ROOT,
        REF_CYCLE,
        PATH_INVALID,
        PATH_OVERLAP,
        BODY_INVALID,
        SKILL_INVALID,
        RUN_COMMAND_MISSING,
        WHERE_INVALID,
        REMOVED_UPSTREAM,
        REMOVED_USE,
        REMOVED_SHARED_POLICY,
        REMOVED_CROSS_MODEL_REF,
        UNDECLARED_ENTRY,
        ORPHAN_ATTACHMENT,
        STALE_IMPORT,
        PARSE_ERROR,
        DUPLICATE_KEY,
        MARKDOWN_STRUCTURE,
        ID_INVALID,
        ID_DUPLICATE,
        ID_EXISTS,
        MEDIUM_UNFIT,
        UNDECLARED_KEY,
        REQUIRED_MISSING,
        TYPE_MISMATCH,
        CHOICE_UNKNOWN,
        REF_INVALID,
        REF_MISSING,
        EXTERNAL_GET_FAILED,
        EXTERNAL_GET_SKIPPED,
        AWARENESS_SYNTAX,
        AWARENESS_MODEL_INVALID,
        AWARENESS_TARGET_INVALID,
        AWARENESS_DUPLICATE,
    ];
}

/// Sort diagnostics into a stable order: by file, line, column, code.
pub fn sort(diags: &mut [Diagnostic]) {
    diags.sort_by(|a, b| {
        (a.file.as_str(), a.line, a.col.unwrap_or(0), a.code.as_str(), a.message.as_str()).cmp(&(
            b.file.as_str(),
            b.line,
            b.col.unwrap_or(0),
            b.code.as_str(),
            b.message.as_str(),
        ))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deprecation_predicate_matches_only_deprecated_warnings() {
        let dep = Diagnostic::deprecated("deprecated-syntax", ".adm/model.adm", 1, None, "old form");
        assert!(dep.is_deprecation());
        assert!(!dep.is_error());
        assert!(!Diagnostic::warning(codes::TEXT_LEADING_QUOTE, ".adm/model.adm", 1, None, "quoted").is_deprecation());
        assert!(!Diagnostic::error("deprecated-syntax", ".adm/model.adm", 1, None, "not a warning").is_deprecation());
    }
}
