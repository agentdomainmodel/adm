//! Declarations → IR: names, roles by place, layer-1 checks.

mod check;
pub mod ir;
pub mod path;

use crate::diag::{Diagnostic, Severity};
use crate::layout;
use crate::syntax::{self, ast};
use std::path::{Path, PathBuf};

/// The declaration file inside a model root.
pub const MODEL_FILE: &str = ".adm/model.adm";

/// Why a model could not be read at all.
#[derive(Debug, Clone, thiserror::Error)]
pub enum LoadError {
    #[error("no model root at {0}: {MODEL_FILE} is missing")]
    NoModel(PathBuf),
    #[error("cannot read {path}: {message}")]
    Io { path: PathBuf, message: String },
    #[error("{}", .0.line_text())]
    Syntax(Diagnostic),
    /// The declaration file holds nothing yet: the first model is still to be designed.
    #[error("no model declared yet in {0}")]
    Undeclared(PathBuf),
}

/// One opened model: source, syntax tree, IR and layer-1 diagnostics.
#[derive(Debug)]
pub struct Model {
    /// Absolute model root.
    pub root: PathBuf,
    pub source: String,
    pub ast: ast::File,
    pub ir: ir::Ir,
    /// Layer-1 diagnostics of this model's declarations.
    pub diagnostics: Vec<Diagnostic>,
    /// SHA of the declaration file, for index invalidation.
    pub fingerprint: String,
    /// The `PATH` the caller gave (`LoadOptions::path`).
    pub search_path: Option<std::ffi::OsString>,
    /// Cache root for the derived SQLite index (`LoadOptions::cache_dir`).
    pub cache_dir: Option<PathBuf>,
}

/// Options for opening a model.
#[derive(Debug, Clone, Default)]
pub struct LoadOptions {
    /// `$HOME`, for `~/` expansion when resolving paths. The core never reads the environment.
    pub home: Option<PathBuf>,
    /// `$PATH`, to find the programs of `run` commands (layer 1). Without it a bare program name is
    /// not judged.
    pub path: Option<std::ffi::OsString>,
    /// User cache directory for the derived SQLite index (`$ADM_CACHE_DIR` or OS standard cache
    /// dir). When `None`, the derived index runs purely in memory without touching disk.
    pub cache_dir: Option<PathBuf>,
}

impl Model {
    /// Open the model at `root`.
    pub fn load(root: &Path, opts: &LoadOptions) -> Result<Model, LoadError> {
        let file = root.join(MODEL_FILE);
        match std::fs::metadata(&file) {
            Ok(md) if md.is_file() => {}
            Ok(_) => return Err(LoadError::NoModel(root.to_path_buf())),
            Err(e) if crate::layout::absent(&e) => return Err(LoadError::NoModel(root.to_path_buf())),
            Err(e) => return Err(LoadError::Io { path: file.clone(), message: e.to_string() }),
        }
        let bytes = std::fs::read(&file).map_err(|e| LoadError::Io { path: file.clone(), message: e.to_string() })?;
        let label = MODEL_FILE.to_string();
        // Not UTF-8 is a declaration problem of the file, reported like a syntax error.
        let source = crate::media::decode(bytes).map_err(|(at, msg)| {
            LoadError::Syntax(crate::diag::Diagnostic::error(crate::diag::codes::SYNTAX_ERROR, label.clone(), at.line, Some(at.col), msg))
        })?;
        if syntax::is_blank(&source) {
            return Err(LoadError::Undeclared(file));
        }
        let parsed = syntax::parse(&source, &label).map_err(LoadError::Syntax)?;
        let fingerprint = blake3::hash(source.as_bytes()).to_hex().to_string();
        let mut m = Model {
            root: root.to_path_buf(),
            source,
            ir: ir::Ir {
                ir_version: ir::IR_VERSION.into(),
                model: ir::IrModel {
                    name: String::new(),
                    title: String::new(),
                    summary: String::new(),
                    span: ir::Span { file: label, start_line: 0, end_line: 0 },
                    policies: vec![],
                },
                elements: vec![],
            },
            ast: parsed.file,
            diagnostics: parsed.warnings,
            fingerprint,
            search_path: opts.path.clone(),
            cache_dir: opts.cache_dir.clone(),
        };
        m.ir = m.build_ir();
        let mut diags = check::check(&m);
        m.diagnostics.append(&mut diags);
        crate::diag::sort(&mut m.diagnostics);
        Ok(m)
    }

    pub fn file_label(&self) -> String {
        MODEL_FILE.to_string()
    }

    /// Whether this model's declarations have errors.
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.severity == Severity::Error)
    }

    pub fn error_count(&self) -> usize {
        self.diagnostics.iter().filter(|d| d.severity == Severity::Error).count()
    }

    pub fn span(&self, lines: ast::Lines) -> ir::Span {
        ir::Span { file: self.file_label(), start_line: lines.start, end_line: lines.end }
    }

    /// Source text of lines `start..=end`, exactly as written.
    pub fn source_lines(&self, start: u32, end: u32) -> String {
        self.source
            .split('\n')
            .skip(start.saturating_sub(1) as usize)
            .take((end + 1).saturating_sub(start) as usize)
            .map(|l| l.strip_suffix('\r').unwrap_or(l))
            .collect::<Vec<_>>()
            .join("\n")
    }

    // ---- lookups ----

    pub fn root_entities(&self) -> impl Iterator<Item = &ir::Entity> {
        self.ir.elements.iter().filter_map(|e| match e {
            ir::Element::Entity(e) => Some(e),
            _ => None,
        })
    }

    pub fn entity(&self, name: &str) -> Option<&ir::Entity> {
        self.root_entities().find(|e| e.name == name)
    }

    pub fn entity_ast(&self, name: &str) -> Option<&ast::EntityBlock> {
        self.ast.items.iter().find_map(|i| match i {
            ast::TopItem::Entity(e) if e.name.value == name => Some(e),
            _ => None,
        })
    }

    pub fn services(&self) -> impl Iterator<Item = &ir::Service> {
        self.ir.elements.iter().filter_map(|e| match e {
            ir::Element::Service(s) => Some(s),
            _ => None,
        })
    }

    /// Root Entities whose boundary holds an Entity named `name`, at any depth.
    pub fn roots_containing(&self, name: &str) -> Vec<&ir::Entity> {
        fn holds(e: &ir::Entity, name: &str) -> bool {
            e.entities.iter().any(|c| c.name == name || holds(c, name))
        }
        self.root_entities().filter(|e| holds(e, name)).collect()
    }

    /// Absolute path of a model-root relative path.
    pub fn abs(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    /// Description from a Skill package's `SKILL.md` frontmatter.
    pub fn skill_description(&self, path: &str) -> Option<String> {
        read_skill(&self.root, path).ok().map(|s| s.description)
    }

    // ---- IR ----

    fn build_ir(&self) -> ir::Ir {
        let a = &self.ast;
        let model = ir::IrModel {
            name: a.model.name.value.clone(),
            title: a.model.title.value.clone(),
            summary: first(&a.model.summary),
            span: self.span(a.model.lines),
            policies: a.model.policies.iter().map(|p| self.policy(p, ir::PolicyScope::Model)).collect(),
        };
        let elements: Vec<ir::Element> = a
            .items
            .iter()
            .map(|item| match item {
                ast::TopItem::Entity(e) => ir::Element::Entity(self.entity_ir(e, true)),
                ast::TopItem::Service(s) => ir::Element::Service(self.activity_ir(s)),
            })
            .collect();
        ir::Ir { ir_version: ir::IR_VERSION.into(), model, elements }
    }

    fn policy(&self, p: &ast::PolicyBlock, scope: ir::PolicyScope) -> ir::Policy {
        ir::Policy {
            name: p.name.value.clone(),
            title: p.title.value.clone(),
            summary: first(&p.summary),
            rule: first(&p.rule),
            rationale: first(&p.rationale),
            scope,
            span: self.span(p.lines),
        }
    }

    fn skill(&self, path: &str) -> ir::Skill {
        ir::Skill { path: path.to_string(), description: self.skill_description(path) }
    }

    fn entity_ir(&self, e: &ast::EntityBlock, root: bool) -> ir::Entity {
        ir::Entity {
            name: e.name.value.clone(),
            title: e.title.value.clone(),
            summary: first(&e.summary),
            identity: first(&e.identity),
            role: if root { ir::Role::Root } else { ir::Role::Child },
            span: self.span(e.lines),
            repository: if root { e.repositories.first().map(|r| self.repository_ir(&e.name.value, r)) } else { None },
            fields: e.fields.iter().map(|f| self.field_ir(f)).collect(),
            invariants: e
                .invariants
                .iter()
                .map(|t| {
                    let (start, end) = if t.multiline { (t.pos.line - 1, t.pos.line + t.line_count) } else { (t.pos.line, t.pos.line) };
                    ir::Invariant { text: t.value.clone(), span: self.span(ast::Lines { start, end }) }
                })
                .collect(),
            policies: e.policies.iter().map(|p| self.policy(p, ir::PolicyScope::Entity)).collect(),
            specs: e.specs.iter().map(|s| self.spec_ir(s)).collect(),
            methods: e.methods.iter().map(|m| self.activity_ir(m)).collect(),
            entities: e.entities.iter().map(|c| self.entity_ir(c, false)).collect(),
        }
    }

    fn repository_ir(&self, entity: &str, r: &ast::Repository) -> ir::Repository {
        let declared = r.paths.first().map(|w| w.value.clone());
        let resolved = if r.medium.is_file() {
            Some(match &declared {
                Some(p) => layout::normalize_rel(p).unwrap_or_else(|_| p.clone()),
                None => layout::default_place(entity, r.medium.as_str()),
            })
        } else {
            None
        };
        ir::Repository {
            medium: r.medium.as_str().into(),
            path: declared,
            resolved_path: resolved,
            body: r.bodies.first().map(|b| b.iter().map(|w| w.value.clone()).collect()).unwrap_or_default(),
            id: r.ids.first().map(|t| t.value.clone()),
            ops: r.ops.iter().map(|o| self.activity_ir(o)).collect(),
            span: self.span(r.lines),
        }
    }

    fn field_ir(&self, f: &ast::Field) -> ir::Field {
        ir::Field {
            key: f.key.value.clone(),
            title: f.title.value.clone(),
            kind: f.ty.kind().into(),
            targets: match &f.ty {
                ast::TypeExpr::Ref(t) => t.iter().map(|w| w.value.clone()).collect(),
                _ => vec![],
            },
            many: f.many > 0,
            required: f.required > 0,
            description: f.descriptions.first().map(|t| t.value.clone()),
            fields: f.fields.iter().map(|s| self.field_ir(s)).collect(),
            options: f
                .options
                .iter()
                .map(|o| ir::ChoiceOption {
                    key: o.key.value.clone(),
                    title: o.title.value.clone(),
                    description: o.descriptions.first().map(|t| t.value.clone()),
                    fields: o.fields.iter().map(|s| self.field_ir(s)).collect(),
                    span: self.span(o.lines),
                })
                .collect(),
            span: self.span(f.lines),
        }
    }

    fn spec_ir(&self, s: &ast::SpecBlock) -> ir::Spec {
        ir::Spec {
            name: s.name.value.clone(),
            title: s.title.value.clone(),
            criteria: first(&s.criteria),
            where_: s.wheres.first().map(|w| {
                w.conditions
                    .iter()
                    .map(|c| ir::Condition {
                        path: c.path.value.clone(),
                        op: c.op.as_str().into(),
                        value: c.value.clone(),
                        span: self.span(ast::Lines { start: c.pos.line, end: c.pos.line }),
                    })
                    .collect()
            }),
            span: self.span(s.lines),
        }
    }

    fn activity_ir(&self, a: &ast::Activity) -> ir::Activity {
        ir::Activity {
            name: a.name.value.clone(),
            title: a.title.value.clone(),
            description: a.descriptions.first().map(|t| t.value.clone()),
            run: a.runs.first().map(|w| w.value.clone()),
            skill: a.skills.first().map(|p| self.skill(&p.value)),
            span: self.span(a.lines),
        }
    }
}

fn first(v: &[ast::Text]) -> String {
    v.first().map(|t| t.value.clone()).unwrap_or_default()
}

/// A Skill package's frontmatter.
#[derive(Debug, Clone)]
pub struct SkillInfo {
    pub name: String,
    pub description: String,
}

/// Read `<root>/<path>/SKILL.md` and its `name`·`description` frontmatter.
pub fn read_skill(root: &Path, path: &str) -> Result<SkillInfo, String> {
    let rel = layout::normalize_rel(path)?;
    let file = root.join(&rel).join("SKILL.md");
    let src = match std::fs::read(&file) {
        Ok(bytes) => crate::media::decode(bytes).map_err(|(at, m)| format!("{rel}/SKILL.md:{}:{}: {m}", at.line, at.col))?,
        Err(e) if crate::layout::absent(&e) => return Err(format!("{rel}/SKILL.md does not exist")),
        Err(e) => return Err(format!("{rel}/SKILL.md cannot be read: {e}")),
    };
    let split = crate::media::markdown::split(&src).map_err(|(_, m)| format!("{rel}/SKILL.md: {m}"))?;
    let Some(fm) = split.frontmatter else {
        return Err(format!("{rel}/SKILL.md has no frontmatter with name and description"));
    };
    let node = crate::media::yaml::parse(fm, 1).map_err(|e| format!("{rel}/SKILL.md: {}", e.message))?;
    let get = |key: &str| match &node {
        crate::media::yaml::Node::Map { entries, .. } => entries.iter().find(|(k, _, _)| k == key).and_then(|(_, _, v)| match v {
            crate::media::yaml::Node::Scalar { text, .. } if !text.trim().is_empty() => Some(text.trim().to_string()),
            _ => None,
        }),
        _ => None,
    };
    let name = get("name").ok_or_else(|| format!("{rel}/SKILL.md frontmatter needs `name`"))?;
    let description = get("description").ok_or_else(|| format!("{rel}/SKILL.md frontmatter needs `description`"))?;
    Ok(SkillInfo { name, description })
}
