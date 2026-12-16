//! Declarations → IR: names, roles by place, `use` and `upstream`, layer-1 checks.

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
    /// An `upstream` line that names the model itself, however the path is written.
    #[error("{0} is this model itself")]
    SelfUpstream(PathBuf),
}

/// Whether two paths name the same folder (resolved on disk when they exist).
fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => layout::clean(a) == layout::clean(b),
    }
}

/// An upstream model as registered by `upstream <alias> <location>`.
#[derive(Debug)]
pub struct UpstreamSlot {
    pub alias: String,
    pub location: String,
    pub path: PathBuf,
    pub line: u32,
    pub model: Result<Box<Model>, LoadError>,
}

impl UpstreamSlot {
    /// The upstream model if it opened without declaration errors.
    pub fn usable(&self) -> Option<&Model> {
        self.model.as_deref().ok().filter(|m| !m.has_errors())
    }
}

/// One opened model: source, syntax tree, IR and layer-1 diagnostics.
#[derive(Debug)]
pub struct Model {
    /// Absolute model root.
    pub root: PathBuf,
    /// How this model's files are shown: `""` for the own model, `<location>/` for an upstream.
    pub prefix: String,
    pub source: String,
    pub ast: ast::File,
    pub ir: ir::Ir,
    /// Layer-1 diagnostics of this model's own declarations.
    pub diagnostics: Vec<Diagnostic>,
    /// `upstream-invalid` of upstreams that cannot be opened: shown by `adm check`, isolated from the
    /// own declaration errors (`spec/03` 0, `D117`).
    pub unopened_upstreams: Vec<Diagnostic>,
    pub upstreams: Vec<UpstreamSlot>,
    /// SHA of the declaration file, for index invalidation.
    pub fingerprint: String,
    /// Whether this model's upstreams were opened (only the own model's are, `spec/01` 6).
    pub upstreams_opened: bool,
    /// The `PATH` the caller gave (`LoadOptions::path`).
    pub search_path: Option<std::ffi::OsString>,
}

/// Options for opening a model.
#[derive(Debug, Clone, Default)]
pub struct LoadOptions {
    /// `$HOME`, for `~/` in upstream locations. The core never reads the environment.
    pub home: Option<PathBuf>,
    /// `$PATH`, to find the programs of `run` commands (layer 1). Without it a bare program name is
    /// not judged.
    pub path: Option<std::ffi::OsString>,
}

impl Model {
    /// Open the model at `root` and its upstream models (not transitively).
    pub fn load(root: &Path, opts: &LoadOptions) -> Result<Model, LoadError> {
        Self::load_inner(root, String::new(), opts, true)
    }

    fn load_inner(root: &Path, prefix: String, opts: &LoadOptions, open_upstreams: bool) -> Result<Model, LoadError> {
        let file = root.join(MODEL_FILE);
        match std::fs::metadata(&file) {
            Ok(md) if md.is_file() => {}
            Ok(_) => return Err(LoadError::NoModel(root.to_path_buf())),
            Err(e) if crate::layout::absent(&e) => return Err(LoadError::NoModel(root.to_path_buf())),
            Err(e) => return Err(LoadError::Io { path: file.clone(), message: e.to_string() }),
        }
        let bytes = std::fs::read(&file).map_err(|e| LoadError::Io { path: file.clone(), message: e.to_string() })?;
        let label = format!("{prefix}{MODEL_FILE}");
        // Not UTF-8 is a declaration problem of the file, reported like a syntax error (`spec/01` 8.1, `D117`).
        let source = crate::media::decode(bytes).map_err(|(at, msg)| {
            LoadError::Syntax(crate::diag::Diagnostic::error(crate::diag::codes::SYNTAX_ERROR, label.clone(), at.line, Some(at.col), msg))
        })?;
        let parsed = syntax::parse(&source, &label).map_err(LoadError::Syntax)?;
        let fingerprint = blake3::hash(source.as_bytes()).to_hex().to_string();
        let mut upstreams = Vec::new();
        for u in &parsed.file.model.upstreams {
            let loc = &u.location.value;
            let expanded = layout::expand_home(loc, opts.home.as_deref());
            let path = layout::clean(&if expanded.is_absolute() { expanded } else { root.join(expanded) });
            let model = if same_dir(&path, root) {
                Err(LoadError::SelfUpstream(path.clone()))
            } else if open_upstreams {
                let p = format!("{}/", loc.trim_end_matches('/'));
                Self::load_inner(&path, p, opts, false).map(Box::new)
            } else {
                Err(LoadError::NoModel(path.clone()))
            };
            upstreams.push(UpstreamSlot { alias: u.alias.value.clone(), location: loc.clone(), path, line: u.lines.start, model });
        }
        let mut m = Model {
            root: root.to_path_buf(),
            prefix,
            source,
            ir: ir::Ir {
                ir_version: ir::IR_VERSION.into(),
                model: ir::IrModel {
                    name: String::new(),
                    title: String::new(),
                    summary: String::new(),
                    span: ir::Span { file: label.clone(), start_line: 0, end_line: 0 },
                    upstreams: vec![],
                    policies: vec![],
                },
                elements: vec![],
            },
            ast: parsed.file,
            diagnostics: parsed.warnings,
            unopened_upstreams: vec![],
            upstreams,
            fingerprint,
            upstreams_opened: open_upstreams,
            search_path: opts.path.clone(),
        };
        m.ir = m.build_ir(open_upstreams);
        let (mut diags, unopened) = check::check(&m, open_upstreams);
        m.diagnostics.append(&mut diags);
        m.unopened_upstreams = unopened;
        crate::diag::sort(&mut m.diagnostics);
        Ok(m)
    }

    pub fn file_label(&self) -> String {
        format!("{}{MODEL_FILE}", self.prefix)
    }

    /// Whether this model's own declarations have errors (upstream errors are isolated).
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

    pub fn upstream(&self, alias: &str) -> Option<&UpstreamSlot> {
        self.upstreams.iter().find(|u| u.alias == alias)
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

    pub fn shared_policies(&self) -> impl Iterator<Item = &ir::Policy> {
        self.ir.elements.iter().filter_map(|e| match e {
            ir::Element::Policy(p) => Some(p),
            _ => None,
        })
    }

    pub fn services(&self) -> impl Iterator<Item = &ir::Service> {
        self.ir.elements.iter().filter_map(|e| match e {
            ir::Element::Service(s) => Some(s),
            _ => None,
        })
    }

    pub fn uses(&self) -> impl Iterator<Item = &ir::UseElement> {
        self.ir.elements.iter().filter_map(|e| match e {
            ir::Element::Use(u) => Some(u),
            _ => None,
        })
    }

    /// The top-level `use <alias>.<name>` element, if declared.
    pub fn use_of(&self, alias: &str, name: &str) -> Option<&ir::UseElement> {
        self.uses().find(|u| u.alias == alias && u.name == name)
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

    fn build_ir(&self, with_upstreams: bool) -> ir::Ir {
        let a = &self.ast;
        let model = ir::IrModel {
            name: a.model.name.value.clone(),
            title: a.model.title.value.clone(),
            summary: first(&a.model.summary),
            span: self.span(a.model.lines),
            upstreams: a
                .model
                .upstreams
                .iter()
                .zip(&self.upstreams)
                .map(|(u, slot)| {
                    let (model, error) = match &slot.model {
                        Ok(m) if with_upstreams => (
                            Some(ir::UpstreamModel {
                                name: m.ir.model.name.clone(),
                                title: m.ir.model.title.clone(),
                                summary: m.ir.model.summary.clone(),
                                span: m.ir.model.span.clone(),
                                policies: m.ir.model.policies.clone(),
                                declaration_errors: m.error_count(),
                            }),
                            None,
                        ),
                        Ok(_) => (None, None),
                        Err(e) => (None, with_upstreams.then(|| e.to_string())),
                    };
                    ir::Upstream {
                        alias: u.alias.value.clone(),
                        location: u.location.value.clone(),
                        path: slot.path.to_string_lossy().into_owned(),
                        span: self.span(u.lines),
                        model,
                        error,
                    }
                })
                .collect(),
            policies: a.model.policies.iter().map(|p| self.policy(p, ir::PolicyScope::Model)).collect(),
        };
        let mut elements: Vec<ir::Element> = a
            .items
            .iter()
            .map(|item| match item {
                ast::TopItem::Entity(e) => ir::Element::Entity(self.entity_ir(e, true)),
                ast::TopItem::Policy(p) => ir::Element::Policy(self.policy(p, ir::PolicyScope::Shared)),
                ast::TopItem::Service(s) => ir::Element::Service(ir::Service {
                    name: s.name.value.clone(),
                    title: s.title.value.clone(),
                    skill: self.skill(&s.skill.value),
                    span: self.span(s.lines),
                }),
                ast::TopItem::Use(u) => ir::Element::Use(self.use_ir(u)),
            })
            .collect();
        // Which Entities apply each shared policy.
        let mut applied: Vec<(String, String)> = Vec::new();
        for e in &elements {
            match e {
                ir::Element::Entity(e) => applied.extend(e.uses.iter().map(|u| (u.clone(), e.name.clone()))),
                ir::Element::Use(u) => applied.extend(u.uses.iter().map(|p| (p.clone(), u.target.clone()))),
                _ => {}
            }
        }
        for e in &mut elements {
            if let ir::Element::Policy(p) = e {
                p.applied_to = applied.iter().filter(|(pol, _)| *pol == p.name).map(|(_, ent)| ent.clone()).collect();
            }
        }
        // The text of each policy applied with `use`: local shared ones and upstream ones (`spec/04` 4).
        let local: Vec<ir::Policy> = elements
            .iter()
            .filter_map(|e| match e {
                ir::Element::Policy(p) if p.scope == ir::PolicyScope::Shared => Some(p.clone()),
                _ => None,
            })
            .collect();
        let resolve = |written: &str| -> Option<ir::Policy> {
            let found = match written.split_once('.') {
                None => local.iter().find(|p| p.name == written).cloned(),
                Some((alias, name)) => self.upstream(alias).and_then(|s| s.model.as_deref().ok()).and_then(|up| {
                    up.ir.elements.iter().find_map(|e| match e {
                        ir::Element::Policy(p) if p.name == name && p.scope == ir::PolicyScope::Shared => Some(p.clone()),
                        _ => None,
                    })
                }),
            };
            found.map(|p| ir::Policy { applied_to: vec![], ..p })
        };
        for e in &mut elements {
            match e {
                ir::Element::Entity(x) => x.applied_policies = x.uses.iter().filter_map(|u| resolve(u)).collect(),
                ir::Element::Use(x) => x.applied_policies = x.uses.iter().filter_map(|u| resolve(u)).collect(),
                _ => {}
            }
        }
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
            applied_to: vec![],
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
            uses: e.uses.iter().map(|w| w.value.clone()).collect(),
            applied_policies: vec![],
            policies: e.policies.iter().map(|p| self.policy(p, ir::PolicyScope::Entity)).collect(),
            specs: e.specs.iter().map(|s| self.spec_ir(s)).collect(),
            methods: e.methods.iter().map(|m| self.method_ir(m)).collect(),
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
            ops: r
                .ops
                .iter()
                .map(|o| ir::Op {
                    name: o.name.value.clone(),
                    title: o.title.value.clone(),
                    run: o.run.as_ref().map(|w| w.value.clone()),
                    description: o.descriptions.first().map(|t| t.value.clone()),
                    span: self.span(o.lines),
                })
                .collect(),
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

    fn method_ir(&self, m: &ast::Method) -> ir::Method {
        let (description, skill) = match &m.body {
            ast::MethodBody::Skill(p) => (None, Some(self.skill(&p.value))),
            ast::MethodBody::Block(d) => (d.first().map(|t| t.value.clone()), None),
        };
        ir::Method { name: m.name.value.clone(), title: m.title.value.clone(), description, skill, span: self.span(m.lines) }
    }

    fn use_ir(&self, u: &ast::UseTop) -> ir::UseElement {
        let (alias, name) = u.target.value.split_once('.').map_or((String::new(), u.target.value.clone()), |(a, n)| (a.into(), n.into()));
        let up = self.upstream(&alias).and_then(|s| s.model.as_deref().ok());
        let (element, title, summary) = match up {
            Some(m) => {
                if let Some(e) = m.entity(&name) {
                    (ir::UseKind::Entity, Some(e.title.clone()), Some(e.summary.clone()))
                } else if let Some(s) = m.services().find(|s| s.name == name) {
                    (ir::UseKind::Service, Some(s.title.clone()), None)
                } else {
                    (ir::UseKind::Unknown, None, None)
                }
            }
            None => (ir::UseKind::Unknown, None, None),
        };
        let b = u.block.clone().unwrap_or_default();
        ir::UseElement {
            target: u.target.value.clone(),
            alias,
            name,
            element,
            title,
            summary,
            span: self.span(u.lines),
            policies: b.policies.iter().map(|p| self.policy(p, ir::PolicyScope::Entity)).collect(),
            uses: b.uses.iter().map(|w| w.value.clone()).collect(),
            applied_policies: vec![],
            specs: b.specs.iter().map(|s| self.spec_ir(s)).collect(),
            methods: b.methods.iter().map(|m| self.method_ir(m)).collect(),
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
