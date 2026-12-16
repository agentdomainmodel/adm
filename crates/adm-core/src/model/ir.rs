//! Standard model data (IR, `spec/04` 4). The Rust types are the schema's source of truth.

use schemars::JsonSchema;
use serde::Serialize;

/// IR version (semver). Within a major version fields are only added (`spec/04` 4).
pub const IR_VERSION: &str = "1.0.0";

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
    pub upstreams: Vec<Upstream>,
    /// Model-wide policies (declared in the model block).
    pub policies: Vec<Policy>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Upstream {
    pub alias: String,
    /// Location as written.
    pub location: String,
    /// Resolved absolute model root.
    pub path: String,
    pub span: Span,
    /// The upstream model's identity and model-wide policies, when it could be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<UpstreamModel>,
    /// Why the upstream could not be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct UpstreamModel {
    pub name: String,
    pub title: String,
    pub summary: String,
    pub span: Span,
    pub policies: Vec<Policy>,
    pub declaration_errors: usize,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)] // serialized data, built once per call
pub enum Element {
    Entity(Entity),
    Policy(Policy),
    Service(Service),
    Use(UseElement),
}

/// An Entity's place: an Aggregate root, or an Entity inside the boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Root,
    Child,
}

/// What a top-level `use` names in its upstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum UseKind {
    Entity,
    Service,
    /// The upstream element could not be found (or the upstream read).
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PolicyScope {
    /// In the model block: applies to the whole model.
    Model,
    /// Inside an Entity (or a `use` block): applies to that Aggregate.
    Entity,
    /// Top-level: applies to the Entities that `use` it.
    Shared,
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
    /// For shared policies: the Entities that apply it (`use`), in declared order.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub applied_to: Vec<String>,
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
    /// Shared policies applied with `use`, as written (`home.NoPlainSecret` for upstream).
    pub uses: Vec<String>,
    /// The shared policies `uses` names that could be found, with their text: an upstream one comes
    /// from the upstream model, its `span` in the upstream file (`spec/04` 4).
    pub applied_policies: Vec<Policy>,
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

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Op {
    pub name: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub span: Span,
}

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
pub struct Method {
    pub name: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skill: Option<Skill>,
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

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Service {
    pub name: String,
    pub title: String,
    pub skill: Skill,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct UseElement {
    /// As written: `<alias>.<element>`.
    pub target: String,
    pub alias: String,
    pub name: String,
    pub element: UseKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub span: Span,
    /// What this model adds (only for Entities).
    pub policies: Vec<Policy>,
    pub uses: Vec<String>,
    /// The shared policies `uses` names that could be found, with their text.
    pub applied_policies: Vec<Policy>,
    pub specs: Vec<Spec>,
    pub methods: Vec<Method>,
}
