//! Syntax tree of `.adm` (`spec/01` 8.2). Every node keeps its source lines.
//!
//! Slots that must appear "exactly once" are kept as lists: counts are a layer-1 check,
//! not a syntax rule (`spec/01` 8.5).

/// A position in the declaration file (1-based line and character column).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pos {
    pub line: u32,
    pub col: u32,
}

/// Lines a node covers (inclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Lines {
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    pub value: String,
    pub pos: Pos,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub value: String,
    pub pos: Pos,
    pub multiline: bool,
    /// Number of source lines the text spans (1 for a one-line text).
    pub line_count: u32,
}

#[derive(Debug, Clone)]
pub struct File {
    pub model: ModelBlock,
    pub items: Vec<TopItem>,
}

#[derive(Debug, Clone)]
pub struct ModelBlock {
    pub name: Word,
    pub title: Word,
    pub summary: Vec<Text>,
    pub upstreams: Vec<Upstream>,
    pub policies: Vec<PolicyBlock>,
    pub lines: Lines,
}

#[derive(Debug, Clone)]
pub struct Upstream {
    pub alias: Word,
    pub location: Word,
    pub lines: Lines,
}

#[derive(Debug, Clone)]
pub enum TopItem {
    Entity(EntityBlock),
    Policy(PolicyBlock),
    Service(Service),
    Use(UseTop),
}

#[derive(Debug, Clone)]
pub struct EntityBlock {
    pub name: Word,
    pub title: Word,
    pub summary: Vec<Text>,
    pub identity: Vec<Text>,
    pub repositories: Vec<Repository>,
    pub fields: Vec<Field>,
    pub invariants: Vec<Text>,
    pub uses: Vec<Word>,
    pub policies: Vec<PolicyBlock>,
    pub specs: Vec<SpecBlock>,
    pub methods: Vec<Method>,
    pub entities: Vec<EntityBlock>,
    pub lines: Lines,
}

#[derive(Debug, Clone)]
pub struct PolicyBlock {
    pub name: Word,
    pub title: Word,
    pub summary: Vec<Text>,
    pub rule: Vec<Text>,
    pub rationale: Vec<Text>,
    pub lines: Lines,
}

#[derive(Debug, Clone)]
pub struct SpecBlock {
    pub name: Word,
    pub title: Word,
    pub criteria: Vec<Text>,
    pub wheres: Vec<WhereBlock>,
    pub lines: Lines,
}

#[derive(Debug, Clone)]
pub struct WhereBlock {
    pub conditions: Vec<Condition>,
    pub lines: Lines,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
    Exists,
    Absent,
}

impl CmpOp {
    pub fn as_str(self) -> &'static str {
        match self {
            CmpOp::Eq => "=",
            CmpOp::Ne => "!=",
            CmpOp::Gt => ">",
            CmpOp::Ge => ">=",
            CmpOp::Lt => "<",
            CmpOp::Le => "<=",
            CmpOp::Exists => "exists",
            CmpOp::Absent => "absent",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Condition {
    pub path: Word,
    pub op: CmpOp,
    pub value: Option<String>,
    pub pos: Pos,
}

#[derive(Debug, Clone)]
pub enum MethodBody {
    Skill(Word),
    Block(Vec<Text>),
}

#[derive(Debug, Clone)]
pub struct Method {
    pub name: Word,
    pub title: Word,
    pub body: MethodBody,
    pub lines: Lines,
}

#[derive(Debug, Clone)]
pub struct Service {
    pub name: Word,
    pub title: Word,
    pub skill: Word,
    pub lines: Lines,
}

#[derive(Debug, Clone)]
pub struct UseTop {
    pub target: Word,
    pub block: Option<UseBlock>,
    pub lines: Lines,
}

#[derive(Debug, Clone, Default)]
pub struct UseBlock {
    pub policies: Vec<PolicyBlock>,
    pub uses: Vec<Word>,
    pub specs: Vec<SpecBlock>,
    pub methods: Vec<Method>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Medium {
    Yaml,
    Markdown,
    Jsonl,
    External,
}

impl Medium {
    pub fn as_str(self) -> &'static str {
        match self {
            Medium::Yaml => "yaml",
            Medium::Markdown => "markdown",
            Medium::Jsonl => "jsonl",
            Medium::External => "external",
        }
    }

    pub fn is_file(self) -> bool {
        self != Medium::External
    }
}

#[derive(Debug, Clone)]
pub struct Repository {
    pub medium: Medium,
    pub medium_pos: Pos,
    pub paths: Vec<Word>,
    pub bodies: Vec<Vec<Word>>,
    pub ids: Vec<Text>,
    pub ops: Vec<OpItem>,
    pub lines: Lines,
}

#[derive(Debug, Clone)]
pub struct OpItem {
    pub name: Word,
    pub title: Word,
    pub run: Option<Word>,
    pub descriptions: Vec<Text>,
    pub lines: Lines,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeExpr {
    Text,
    Number,
    Date,
    Choice,
    Group,
    Ref(Vec<Word>),
}

impl TypeExpr {
    pub fn kind(&self) -> &'static str {
        match self {
            TypeExpr::Text => "text",
            TypeExpr::Number => "number",
            TypeExpr::Date => "date",
            TypeExpr::Choice => "choice",
            TypeExpr::Group => "group",
            TypeExpr::Ref(_) => "ref",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Field {
    pub key: Word,
    pub title: Word,
    pub ty: TypeExpr,
    pub many: u32,
    pub required: u32,
    pub has_block: bool,
    pub descriptions: Vec<Text>,
    pub fields: Vec<Field>,
    pub options: Vec<ChoiceOption>,
    pub lines: Lines,
}

#[derive(Debug, Clone)]
pub struct ChoiceOption {
    pub key: Word,
    pub title: Word,
    pub descriptions: Vec<Text>,
    pub fields: Vec<Field>,
    pub lines: Lines,
}
