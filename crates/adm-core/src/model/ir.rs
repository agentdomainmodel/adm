//! Standard model data (IR, `spec/04` 4). The Rust types are the schema's source of truth.

use schemars::JsonSchema;
use serde::Serialize;

/// IR version (semver). Pre-1.0 (`0.x`) until `adm` 1.0 freezes it; within a major version fields are only added.
pub const IR_VERSION: &str = "0.2.0";

/// Source lines of a declaration piece.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Span {
    pub file: String,
    pub start_line: u32,
    pub end_line: u32,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Ir {
    pub ir_version: String,
    pub model: IrModel,
    /// Top-level elements in declared order.
    pub elements: Vec<Element>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct IrModel {
    pub name: String,
    pub title: String,
    pub summary: String,
    pub span: Span,
    /// Model-wide policies (declared in the model block).
    pub policies: Vec<Policy>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)] // serialized data, built once per call
pub enum Element {
    Entity(Entity),
    Service(Service),
}

/// An Entity's place: an Aggregate root, or an Entity inside the boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Root,
    Child,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PolicyScope {
    /// In the model block: applies to the whole model.
    Model,
    /// Inside an Entity: applies to that Aggregate.
    Entity,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Policy {
    pub name: String,
    pub title: String,
    pub summary: String,
    pub rule: String,
    pub rationale: String,
    pub scope: PolicyScope,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Entity {
    pub name: String,
    pub title: String,
    pub summary: String,
    pub identity: String,
    pub role: Role,
    pub span: Span,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<Repository>,
    pub fields: Vec<Field>,
    pub invariants: Vec<Invariant>,
    pub policies: Vec<Policy>,
    pub specs: Vec<Spec>,
    pub methods: Vec<Method>,
    pub entities: Vec<Entity>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Repository {
    pub medium: String,
    /// `path` as written, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Resolved instance place relative to the model root (file media only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_path: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub body: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub ops: Vec<Op>,
    pub span: Span,
}

/// Common IR shape for `op`, `method` and `service` (`spec/01` 5.5).
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Activity {
    pub name: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skill: Option<Skill>,
    pub span: Span,
}

pub type Op = Activity;
pub type Method = Activity;
pub type Service = Activity;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Field {
    pub key: String,
    pub title: String,
    /// text, number, date, ref, choice or group.
    #[serde(rename = "type")]
    pub kind: String,
    /// `ref` targets as written.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub targets: Vec<String>,
    pub many: bool,
    pub required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Sub-fields of a `group`.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub fields: Vec<Field>,
    /// Options of a `choice`.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub options: Vec<ChoiceOption>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ChoiceOption {
    pub key: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub fields: Vec<Field>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Spec {
    pub name: String,
    pub title: String,
    pub criteria: String,
    #[serde(rename = "where", skip_serializing_if = "Option::is_none")]
    pub where_: Option<Vec<Condition>>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Condition {
    pub path: String,
    pub op: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    pub span: Span,
}

/// An `invariant` line of an Aggregate root.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Invariant {
    pub text: String,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Skill {
    /// Path as written (model-root relative).
    pub path: String,
    /// `SKILL.md` frontmatter description, if it could be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}
