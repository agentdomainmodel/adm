//! `adm model <target>`: one element of the model, gathered from everywhere it is written (`spec/04` 2.1).

use super::brief::{Piece, head, piece};
use super::world::World;
use super::{Anchor, CmdError, Context};
use crate::model::{Model, ir};
use schemars::JsonSchema;
use serde::Serialize;

/// Where a declaration part comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DeclFrom {
    /// The element's own declaration in this model.
    Own,
    /// The declaration in the upstream it comes from.
    Upstream { alias: String },
    /// What this model's `use` block adds.
    AddedHere,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DeclPart {
    pub from: DeclFrom,
    pub source: String,
    pub span: ir::Span,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AppliedPolicy {
    /// As written in `use`.
    pub name: String,
    pub source: String,
    pub span: ir::Span,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct OutRef {
    pub field: String,
    /// The target as seen from this model (`Trip`, `home.Email`), or as written in the upstream when it
    /// is not resolved.
    pub target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Not resolved: an upstream of an upstream (`spec/01` 6).
    pub resolved: bool,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct InRef {
    pub entity: String,
    pub field: String,
    pub title: String,
}

/// Computed info for a `skill` or `run` method (`spec/04` 2.1). Prose-only methods are already in `## Declaration`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(tag = "form", rename_all = "snake_case")]
pub enum MethodView {
    Skill {
        name: String,
        skill_md: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },
    Run {
        name: String,
        runs_in: RunsIn,
    },
}

/// How an op is called.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OpCall {
    /// `get` with a command: `adm read <Entity>/<id>`.
    Read,
    /// `get` performed by the agent: `adm read` shows how.
    ReadShowsHow,
    /// `get` as a Skill package: `adm read` points at its `SKILL.md`.
    ReadSkill,
    /// Another op with a command: `adm run <Entity>.<op>`.
    Run,
    /// Another op as a Skill package.
    Skill,
    /// An op performed by the agent.
    Agent,
}

/// Where a `run` command runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RunsIn {
    ModelRoot,
    UpstreamRoot { location: String },
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct OpView {
    pub name: String,
    pub call: OpCall,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runs_in: Option<RunsIn>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skill_md: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RepoView {
    pub medium: String,
    /// Whether `path` is written in the declaration.
    pub place_declared: bool,
    /// The `path` as written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub written_path: Option<String>,
    /// The instance files, model-relative (`adm_instances/Trip/<id>.yaml`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// An external Entity without fields: its `op get` output is shown as is.
    pub get_output_as_is: bool,
    pub ops: Vec<OpView>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct TemplateView {
    pub language: String,
    pub text: String,
    /// The `jsonl` file the template's lines go into.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jsonl_file: Option<String>,
}

/// What kind of element a latent map item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LatentKind {
    Entity,
    Service,
    Policy,
}

/// Whether this model uses an upstream element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LatentUse {
    Used,
    NotUsed,
    /// A shared Policy: applied with `use` inside an Entity.
    SharedPolicy,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct LatentItem {
    /// The head line in the upstream as written (`entity Email (메일)`), and where it is.
    pub source: String,
    pub span: ir::Span,
    pub kind: LatentKind,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub medium: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    pub used: LatentUse,
}

/// What kind of report `adm model` gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModelKind {
    Entity,
    Policy,
    Service,
    Upstream,
    /// The name is inside Aggregates (`inside`).
    Redirect,
    /// No target was given.
    None,
}

/// Where a Policy applies, seen from this model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PolicyReach {
    /// In this model's `model` block.
    ModelWide,
    /// In the upstream's `model` block: it applies here too.
    UpstreamModelWide,
    /// A shared Policy of this model, applied by these Entities.
    AppliedTo { entities: Vec<String> },
    /// A shared Policy of the upstream, applied here by these (none: not applied here).
    AppliedHere { entities: Vec<String> },
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ServiceSkill {
    pub skill_md: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ModelReport {
    pub root: String,
    pub anchor: Anchor,
    pub target: String,
    pub kind: ModelKind,
    /// The element's name (and the upstream alias it comes from), title and, for an upstream, its location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Where the element is declared.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<ir::Span>,
    /// An upstream's model file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declared_in: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// For an upstream element: whether this model uses it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used: Option<bool>,
    /// For an upstream: its declaration errors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declaration_errors: Option<usize>,
    /// For a redirect: the Aggregate roots the name is inside of.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub inside: Vec<String>,
    pub notes: Vec<super::Note>,
    pub declaration: Vec<DeclPart>,
    pub applied_policies: Vec<AppliedPolicy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outgoing: Option<Vec<OutRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub incoming: Option<Vec<InRef>>,
    pub methods: Vec<MethodView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<RepoView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<TemplateView>,
    /// A Policy's reach.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reach: Option<PolicyReach>,
    /// A Service's Skill (when the Service is a Skill).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skill: Option<ServiceSkill>,
    /// Where a `run` Service executes (when the Service has `run`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runs_in: Option<RunsIn>,
    /// `adm model <alias>.`: the upstream's latent map.
    pub map: Vec<LatentItem>,
}

impl ModelReport {
    fn new(ctx: &Context, target: &str, kind: ModelKind) -> Self {
        ModelReport {
            root: ctx.root_str(),
            anchor: ctx.anchor,
            target: target.into(),
            kind,
            name: None,
            alias: None,
            title: None,
            location: None,
            span: None,
            declared_in: None,
            summary: None,
            used: None,
            declaration_errors: None,
            inside: vec![],
            notes: vec![],
            declaration: vec![],
            applied_policies: vec![],
            outgoing: None,
            incoming: None,
            methods: vec![],
            repository: None,
            template: None,
            reach: None,
            skill: None,
            runs_in: None,
            map: vec![],
        }
    }
}

/// Where Entities inside a boundary or Entity-level policies live: their roots.
fn roots_with_policy<'m>(m: &'m Model, name: &str) -> Vec<&'m ir::Entity> {
    m.root_entities().filter(|e| e.policies.iter().any(|p| p.name == name)).collect()
}

pub fn run(ctx: &Context, target: Option<&str>) -> Result<ModelReport, CmdError> {
    let Some(target) = target else {
        return Ok(ModelReport::new(ctx, "", ModelKind::None));
    };
    let model = ctx.open()?;
    let world = if model.has_errors() { None } else { Some(World::open(&model)?) };
    let mut r = ModelReport::new(ctx, target, ModelKind::None);
    match target.split_once('.') {
        Some((alias, "")) => upstream_map(&model, world.as_ref(), alias, &mut r)?,
        Some((alias, name)) => {
            let up = super::upstream(&model, alias, super::Need::Declarations)?;
            element(&model, world.as_ref(), up, Some(alias), name, &mut r)?;
        }
        None => element(&model, world.as_ref(), &model, None, target, &mut r)?,
    }
    if model.has_errors() && r.repository.is_some() {
        r.notes.push(super::Note::InstanceDataSkipped);
    }
    Ok(r)
}

/// One element named `name` in `owner` (the own model, or the upstream `alias`).
fn element(
    model: &Model,
    world: Option<&World>,
    owner: &Model,
    alias: Option<&str>,
    name: &str,
    r: &mut ModelReport,
) -> Result<(), CmdError> {
    let q = |n: &str| alias.map_or(n.to_string(), |a| format!("{a}.{n}"));
    r.alias = alias.map(str::to_string);
    let used = alias.map(|a| model.use_of(a, name).is_some());
    if let Some(e) = owner.entity(name) {
        r.kind = ModelKind::Entity;
        r.used = used;
        entity(model, world, owner, alias, e, r);
        return Ok(());
    }
    if let Some(s) = owner.services().find(|s| s.name == name) {
        r.kind = ModelKind::Service;
        r.name = Some(q(name));
        r.title = Some(s.title.clone());
        r.span = Some(s.span.clone());
        r.used = used;
        let pc = piece(owner, &s.span);
        r.declaration.push(DeclPart { from: DeclFrom::Own, source: pc.source, span: pc.span });
        if let Some(sk) = &s.skill {
            r.skill = Some(ServiceSkill {
                skill_md: format!("{}{}/SKILL.md", owner.prefix, sk.path.trim_end_matches('/')),
                description: sk.description.clone(),
            });
        }
        if s.run.is_some() {
            r.runs_in = Some(match alias {
                Some(_) => RunsIn::UpstreamRoot { location: owner.prefix.trim_end_matches('/').to_string() },
                None => RunsIn::ModelRoot,
            });
        }
        return Ok(());
    }
    let model_wide = owner.ir.model.policies.iter().find(|p| p.name == name);
    let shared = owner.shared_policies().find(|p| p.name == name);
    if let Some(p) = model_wide.or(shared) {
        r.kind = ModelKind::Policy;
        r.name = Some(q(name));
        r.title = Some(p.title.clone());
        r.span = Some(p.span.clone());
        let pc = piece(owner, &p.span);
        r.declaration.push(DeclPart { from: DeclFrom::Own, source: pc.source, span: pc.span });
        r.reach = Some(match (model_wide.is_some(), alias) {
            (true, None) => PolicyReach::ModelWide,
            (true, Some(_)) => PolicyReach::UpstreamModelWide,
            (false, None) => PolicyReach::AppliedTo { entities: p.applied_to.clone() },
            (false, Some(_)) => PolicyReach::AppliedHere {
                entities: model
                    .root_entities()
                    .filter(|e| e.uses.iter().any(|u| *u == q(name)))
                    .map(|e| e.name.clone())
                    .chain(model.uses().filter(|u| u.uses.iter().any(|x| *x == q(name))).map(|u| u.target.clone()))
                    .collect(),
            },
        });
        return Ok(());
    }
    let mut roots: Vec<&ir::Entity> = owner.roots_containing(name);
    if roots.is_empty() {
        roots = roots_with_policy(owner, name);
    }
    if !roots.is_empty() {
        r.kind = ModelKind::Redirect;
        r.name = Some(name.to_string());
        r.inside = roots.iter().map(|e| e.name.clone()).collect();
        return Ok(());
    }
    Err(CmdError::result("not-found", format!("no element `{}` · adm brief", q(name))))
}

fn entity(model: &Model, world: Option<&World>, owner: &Model, alias: Option<&str>, e: &ir::Entity, r: &mut ModelReport) {
    let qualified = alias.map_or(e.name.clone(), |a| format!("{a}.{}", e.name));
    r.name = Some(qualified.clone());
    r.title = Some(e.title.clone());
    r.span = Some(e.span.clone());
    let own = piece(owner, &e.span);
    let used = alias.and_then(|a| model.use_of(a, &e.name));
    match alias {
        None => r.declaration.push(DeclPart { from: DeclFrom::Own, source: own.source, span: own.span }),
        Some(a) => {
            r.declaration.push(DeclPart { from: DeclFrom::Upstream { alias: a.to_string() }, source: own.source, span: own.span });
            if let Some(u) = used {
                let pc = piece(model, &u.span);
                r.declaration.push(DeclPart { from: DeclFrom::AddedHere, source: pc.source, span: pc.span });
            }
        }
    }
    // An upstream this Entity takes policies or references from but that cannot be opened (`D117`).
    let mut unreadable: Vec<String> = Vec::new();
    let written =
        e.uses.iter().chain(used.into_iter().flat_map(|u| u.uses.iter())).cloned().chain(ref_fields(e, "").into_iter().map(|(_, t)| t));
    for w in written {
        let Some((a, _)) = w.split_once('.') else { continue };
        if alias.is_some() || unreadable.iter().any(|x| x == a) {
            continue;
        }
        if let Some(Err(err)) = model.upstream(a).map(|s| &s.model) {
            unreadable.push(a.to_string());
            r.notes.push(super::Note::UpstreamUnreadable { alias: a.to_string(), message: err.to_string() });
        }
    }
    // Applied shared policies: the declaring model's own `use`, then what this model adds.
    let mut uses: Vec<(String, &Model)> = e.uses.iter().map(|u| (u.clone(), owner)).collect();
    if let Some(u) = used {
        uses.extend(u.uses.iter().map(|x| (x.clone(), model)));
    }
    for (name, m) in uses {
        let found: Option<(&Model, &ir::Policy)> = match name.split_once('.') {
            None => m.shared_policies().find(|p| p.name == name).map(|p| (m, p)),
            Some((a, n)) if m.upstreams_opened => m
                .upstream(a)
                .and_then(|s| s.model.as_deref().ok())
                .and_then(|up| up.shared_policies().find(|p| p.name == n).map(|p| (up, p))),
            Some(_) => None,
        };
        if let Some((pm, p)) = found {
            let pc: Piece = piece(pm, &p.span);
            let shown = if std::ptr::eq(m, owner) { alias.map_or(name.clone(), |a| format!("{a}.{name}")) } else { name.clone() };
            r.applied_policies.push(AppliedPolicy { name: shown, source: pc.source, span: pc.span });
        }
    }
    // References.
    let mut outgoing = Vec::new();
    for (field, target) in ref_fields(e, "") {
        let (shown, decl, resolved) = match (alias, target.split_once('.')) {
            (None, None) => (target.clone(), model.entity(&target), true),
            (None, Some((a, n))) => {
                (target.clone(), model.upstream(a).and_then(|s| s.model.as_deref().ok()).and_then(|up| up.entity(n)), true)
            }
            (Some(a), None) => (format!("{a}.{target}"), owner.entity(&target), true),
            (Some(_), Some(_)) => (target.clone(), None, false),
        };
        outgoing.push(OutRef {
            field,
            target: shown,
            title: decl.map(|d| d.title.clone()),
            summary: decl.map(|d| d.summary.clone()),
            resolved,
        });
    }
    r.outgoing = Some(outgoing);
    let mut incoming = Vec::new();
    for other in model.root_entities() {
        for (field, target) in ref_fields(other, "") {
            if target == qualified {
                incoming.push(InRef { entity: other.name.clone(), field, title: other.title.clone() });
            }
        }
    }
    r.incoming = Some(incoming);
    // Skill and run methods: the declaring model's, then those added here.
    let owner_runs_in = match alias {
        Some(_) => RunsIn::UpstreamRoot { location: owner.prefix.trim_end_matches('/').to_string() },
        None => RunsIn::ModelRoot,
    };
    let mut methods: Vec<(&ir::Method, &Model, RunsIn)> = e.methods.iter().map(|m| (m, owner, owner_runs_in.clone())).collect();
    if let Some(u) = used {
        methods.extend(u.methods.iter().map(|m| (m, model, RunsIn::ModelRoot)));
    }
    for (m, mm, m_runs_in) in methods {
        if let Some(s) = &m.skill {
            r.methods.push(MethodView::Skill {
                name: m.name.clone(),
                skill_md: format!("{}{}/SKILL.md", mm.prefix, s.path.trim_end_matches('/')),
                description: s.description.clone(),
            });
        } else if m.run.is_some() {
            r.methods.push(MethodView::Run { name: m.name.clone(), runs_in: m_runs_in });
        }
    }
    // Repository.
    if let Some(repo) = &e.repository {
        let runs_in = owner_runs_in;
        let mut view = RepoView {
            medium: repo.medium.clone(),
            place_declared: repo.path.is_some(),
            written_path: repo.path.clone(),
            place: None,
            path: None,
            count: None,
            get_output_as_is: repo.medium == "external" && e.fields.is_empty(),
            ops: vec![],
        };
        if let (false, Some(place)) = (repo.medium == "external", &repo.resolved_path) {
            let ext = match repo.medium.as_str() {
                "jsonl" => String::new(),
                "markdown" => "/<id>.md".into(),
                _ => "/<id>.yaml".into(),
            };
            view.place = Some(format!("{}{place}{ext}", owner.prefix));
            view.path = Some(owner.abs(place).display().to_string());
            // An upstream with declaration errors gives no instance data, by rule (`spec/03` 0).
            let isolated = alias.is_some() && owner.has_errors();
            if let (Some(w), false) = (world, isolated) {
                let counted = match alias {
                    None => w.own.count(&e.name).map_err(|x| x.to_string()),
                    Some(a) => w.upstream_index(a).and_then(|ix| ix.count(&e.name).map_err(|x| x.to_string())),
                };
                match counted {
                    Ok(n) => view.count = Some(n),
                    Err(message) => r.notes.push(super::Note::IndexUnavailable { alias: alias.map(str::to_string), message }),
                }
            }
        }
        for op in &repo.ops {
            let (call, skill_md, description) = match (op.name.as_str(), &op.run, &op.skill) {
                ("get", Some(_), _) => (OpCall::Read, None, None),
                ("get", None, Some(sk)) => {
                    (OpCall::ReadSkill, Some(format!("{}{}/SKILL.md", owner.prefix, sk.path.trim_end_matches('/'))), sk.description.clone())
                }
                ("get", None, None) => (OpCall::ReadShowsHow, None, None),
                (_, Some(_), _) => (OpCall::Run, None, None),
                (_, None, Some(sk)) => {
                    (OpCall::Skill, Some(format!("{}{}/SKILL.md", owner.prefix, sk.path.trim_end_matches('/'))), sk.description.clone())
                }
                (_, None, None) => (OpCall::Agent, None, None),
            };
            view.ops.push(OpView { name: op.name.clone(), call, runs_in: op.run.as_ref().map(|_| runs_in.clone()), skill_md, description });
        }
        r.repository = Some(view);
    }
    r.template = super::template::template(e).map(|(language, text, jsonl_file)| TemplateView { language, text, jsonl_file });
}

/// Every `ref` field of an Entity at any depth: `(kind path, target as written)`.
fn ref_fields(e: &ir::Entity, prefix: &str) -> Vec<(String, String)> {
    fn fields(fs: &[ir::Field], prefix: &str, out: &mut Vec<(String, String)>) {
        for f in fs {
            let p = if prefix.is_empty() { f.key.clone() } else { format!("{prefix}.{}", f.key) };
            for t in &f.targets {
                out.push((p.clone(), t.clone()));
            }
            fields(&f.fields, &p, out);
            for o in &f.options {
                fields(&o.fields, &format!("{p}.{}", o.key), out);
            }
        }
    }
    let mut out = Vec::new();
    fields(&e.fields, prefix, &mut out);
    for c in &e.entities {
        let p = if prefix.is_empty() { c.name.clone() } else { format!("{prefix}.{}", c.name) };
        out.extend(ref_fields(c, &p));
    }
    out
}

/// `adm model <alias>.`: what the upstream offers, latent unless used here (`spec/04` 2.1).
fn upstream_map(model: &Model, world: Option<&World>, alias: &str, r: &mut ModelReport) -> Result<(), CmdError> {
    let up = super::upstream(model, alias, super::Need::Declarations)?;
    let slot = model.upstream(alias).ok_or_else(|| CmdError::cannot_run("invalid-argument", format!("no upstream `{alias}`")))?;
    r.kind = ModelKind::Upstream;
    r.alias = Some(alias.to_string());
    r.title = Some(up.ir.model.title.clone());
    r.location = Some(slot.location.clone());
    r.declared_in = Some(up.file_label());
    r.summary = Some(up.ir.model.summary.clone());
    if up.has_errors() {
        r.declaration_errors = Some(up.error_count());
    }
    let ix = match world.map(|w| w.upstream_index(alias)) {
        Some(Ok(ix)) => Some(ix),
        Some(Err(message)) => {
            r.notes.push(super::Note::IndexUnavailable { alias: Some(alias.to_string()), message });
            None
        }
        None => None,
    };
    for el in &up.ir.elements {
        let item = match el {
            ir::Element::Entity(e) => {
                let medium = e.repository.as_ref().map(|x| x.medium.clone());
                let file = medium.as_deref().is_some_and(|m| m != "external");
                LatentItem {
                    source: head(up, e.span.start_line),
                    span: super::brief::line_span(up, e.span.start_line),
                    kind: LatentKind::Entity,
                    name: e.name.clone(),
                    summary: Some(e.summary.clone()),
                    count: match (ix, file) {
                        (Some(i), true) => Some(i.count(&e.name).map_err(|x| CmdError::cannot_run("index-error", x.to_string()))?),
                        _ => None,
                    },
                    medium,
                    used: used_status(model, alias, &e.name),
                }
            }
            ir::Element::Service(s) => LatentItem {
                source: head(up, s.span.start_line),
                span: super::brief::line_span(up, s.span.start_line),
                kind: LatentKind::Service,
                name: s.name.clone(),
                summary: None,
                medium: None,
                count: None,
                used: used_status(model, alias, &s.name),
            },
            ir::Element::Policy(p) => LatentItem {
                source: head(up, p.span.start_line),
                span: super::brief::line_span(up, p.span.start_line),
                kind: LatentKind::Policy,
                name: p.name.clone(),
                summary: Some(p.summary.clone()),
                medium: None,
                count: None,
                used: LatentUse::SharedPolicy,
            },
            ir::Element::Use(_) => continue, // the upstream's own upstream elements are not followed
        };
        r.map.push(item);
    }
    Ok(())
}

fn used_status(model: &Model, alias: &str, name: &str) -> LatentUse {
    match model.use_of(alias, name) {
        Some(_) => LatentUse::Used,
        None => LatentUse::NotUsed,
    }
}
