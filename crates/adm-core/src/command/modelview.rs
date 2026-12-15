//! `adm model <target>`: one element of the model, gathered from everywhere it is written (`spec/04` 2.1).

use super::brief::{Piece, head, piece};
use super::world::World;
use super::{Anchor, CmdError, Context};
use crate::model::{Model, ir};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DeclPart {
    /// `None` for the own declaration, `upstream <alias>` or `added here` for a used upstream Entity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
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
    /// The target as seen from this model (`Trip`, `home.Email`).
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

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct MethodSkill {
    pub name: String,
    pub skill_md: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct OpView {
    pub name: String,
    /// How to call it: `adm read Mail/<id>`, `adm op Mail.search [args…]`, or `performed by the agent`.
    pub call: String,
    /// Where its `run` runs: `the model root` or `upstream root <location>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runs_in: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct RepoView {
    pub medium: String,
    /// `path omitted → adm_instances/Trip/<id>.yaml` or `path docs/decisions → docs/decisions/<id>.md`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    pub notes: Vec<String>,
    pub ops: Vec<OpView>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct TemplateView {
    pub language: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct LatentItem {
    /// The head line in the upstream (`entity Email (메일)`).
    pub head: String,
    pub kind: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub medium: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// `used here as home.Email`, `not used here`, or how to apply a shared Policy.
    pub status: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ModelReport {
    pub root: String,
    pub anchor: Anchor,
    pub target: String,
    /// `entity`, `policy`, `service`, `upstream`, `redirect` or `none`.
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declared_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Computed `→` lines shown under the head.
    pub notes: Vec<String>,
    pub declaration: Vec<DeclPart>,
    pub applied_policies: Vec<AppliedPolicy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outgoing: Option<Vec<OutRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub incoming: Option<Vec<InRef>>,
    pub methods: Vec<MethodSkill>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<RepoView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<TemplateView>,
    /// Lines after the declaration (a Policy's scope, a Service's `SKILL.md`).
    pub after: Vec<String>,
    /// `adm model <alias>.`: the upstream's latent map.
    pub map: Vec<LatentItem>,
}

impl ModelReport {
    fn new(ctx: &Context, target: &str, kind: &str) -> Self {
        ModelReport {
            root: ctx.root_str(),
            anchor: ctx.anchor,
            target: target.into(),
            kind: kind.into(),
            head: None,
            declared_at: None,
            summary: None,
            notes: vec![],
            declaration: vec![],
            applied_policies: vec![],
            outgoing: None,
            incoming: None,
            methods: vec![],
            repository: None,
            template: None,
            after: vec![],
            map: vec![],
        }
    }
}

fn at(span: &ir::Span) -> String {
    format!("{}:{}", span.file, crate::render::lines(span.start_line, span.end_line))
}

/// Where Entities inside a boundary or Entity-level policies live: their roots.
fn roots_with_policy<'m>(m: &'m Model, name: &str) -> Vec<&'m ir::Entity> {
    m.root_entities().filter(|e| e.policies.iter().any(|p| p.name == name)).collect()
}

pub fn run(ctx: &Context, target: Option<&str>) -> Result<ModelReport, CmdError> {
    let Some(target) = target else {
        let mut r = ModelReport::new(ctx, "", "none");
        r.notes.push("for the model map, run adm brief".into());
        return Ok(r);
    };
    let model = ctx.open()?;
    let world = if model.has_errors() { None } else { Some(World::open(&model)?) };
    let mut r = ModelReport::new(ctx, target, "none");
    match target.split_once('.') {
        Some((alias, "")) => upstream_map(&model, world.as_ref(), alias, &mut r)?,
        Some((alias, name)) => {
            let slot = model.upstream(alias).ok_or_else(|| CmdError::result("not-found", format!("no upstream `{alias}` · adm brief")))?;
            let up = slot
                .model
                .as_deref()
                .map_err(|e| CmdError::cannot_run("upstream-unavailable", format!("upstream `{alias}` cannot be read: {e}")))?;
            element(&model, world.as_ref(), up, Some(alias), name, &mut r)?;
        }
        None => element(&model, world.as_ref(), &model, None, target, &mut r)?,
    }
    if model.has_errors() && r.repository.is_some() {
        r.notes.push("instance data skipped: declaration errors".into());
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
    let not_used = |r: &mut ModelReport| {
        if let Some(a) = alias
            && model.use_of(a, name).is_none()
        {
            r.notes.push(format!("not used in this model: add \"use {a}.{name}\" to use it"));
        }
    };
    if let Some(e) = owner.entity(name) {
        r.kind = "entity".into();
        not_used(r);
        entity(model, world, owner, alias, e, r);
        return Ok(());
    }
    if let Some(s) = owner.services().find(|s| s.name == name) {
        r.kind = "service".into();
        r.head = Some(format!("{} ({}) · Service", q(name), s.title));
        r.declared_at = Some(at(&s.span));
        not_used(r);
        r.declaration.push(DeclPart { label: None, source: head(owner, s.span.start_line), span: s.span.clone() });
        r.after.push(format!("SKILL.md: {}{}/SKILL.md", owner.prefix, s.skill.path.trim_end_matches('/')));
        if let Some(d) = &s.skill.description {
            r.after.push(format!("  {d}"));
        }
        return Ok(());
    }
    let model_wide = owner.ir.model.policies.iter().find(|p| p.name == name);
    let shared = owner.shared_policies().find(|p| p.name == name);
    if let Some(p) = model_wide.or(shared) {
        r.kind = "policy".into();
        r.head = Some(format!("{} ({}) · Policy", q(name), p.title));
        r.declared_at = Some(at(&p.span));
        let pc = piece(owner, &p.span);
        r.declaration.push(DeclPart { label: None, source: pc.source, span: pc.span });
        match (model_wide.is_some(), alias) {
            (true, None) => r.after.push("model-wide Policy (declared in model block)".into()),
            (true, Some(a)) => r.after.push(format!("model-wide Policy of upstream {a}: it applies here too")),
            (false, None) => r.after.push(format!("applied to: {}", p.applied_to.join(", "))),
            (false, Some(a)) => {
                let here: Vec<String> = model
                    .root_entities()
                    .filter(|e| e.uses.iter().any(|u| *u == q(name)))
                    .map(|e| e.name.clone())
                    .chain(model.uses().filter(|u| u.uses.iter().any(|x| *x == q(name))).map(|u| u.target.clone()))
                    .collect();
                if here.is_empty() {
                    r.after.push(format!("shared Policy · apply with \"use {a}.{name}\" inside an Entity"));
                } else {
                    r.after.push(format!("applied here to: {}", here.join(", ")));
                }
            }
        }
        return Ok(());
    }
    let mut roots: Vec<&ir::Entity> = owner.roots_containing(name);
    let mut what = "inside Aggregate";
    if roots.is_empty() {
        roots = roots_with_policy(owner, name);
        what = "inside Aggregate";
    }
    if !roots.is_empty() {
        r.kind = "redirect".into();
        let to: Vec<String> = roots.iter().map(|e| format!("{} {}: adm model {}", what, e.name, q(&e.name))).collect();
        r.notes.push(format!("{name} is {}", to.join("; ")));
        return Ok(());
    }
    Err(CmdError::result("not-found", format!("no element `{}` · adm brief", q(name))))
}

fn entity(model: &Model, world: Option<&World>, owner: &Model, alias: Option<&str>, e: &ir::Entity, r: &mut ModelReport) {
    let qualified = alias.map_or(e.name.clone(), |a| format!("{a}.{}", e.name));
    r.head = Some(match alias {
        Some(a) => format!("{qualified} ({}) · Aggregate root from upstream {a}", e.title),
        None => format!("{} ({}) · Aggregate root", e.name, e.title),
    });
    r.declared_at = Some(at(&e.span));
    let own = piece(owner, &e.span);
    let used = alias.and_then(|a| model.use_of(a, &e.name));
    match alias {
        None => r.declaration.push(DeclPart { label: None, source: own.source, span: own.span }),
        Some(a) => {
            r.declaration.push(DeclPart { label: Some(format!("upstream {a}")), source: own.source, span: own.span });
            if let Some(u) = used {
                let pc = piece(model, &u.span);
                r.declaration.push(DeclPart { label: Some("added here".into()), source: pc.source, span: pc.span });
            }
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
            (Some(a), Some(_)) => (format!("{target} (upstream of {a}, not resolved)"), None, false),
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
    // Skill methods: the declaring model's, then those added here.
    let mut methods: Vec<(&ir::Method, &Model)> = e.methods.iter().map(|m| (m, owner)).collect();
    if let Some(u) = used {
        methods.extend(u.methods.iter().map(|m| (m, model)));
    }
    for (m, mm) in methods {
        if let Some(s) = &m.skill {
            r.methods.push(MethodSkill {
                name: m.name.clone(),
                skill_md: format!("{}{}/SKILL.md", mm.prefix, s.path.trim_end_matches('/')),
                description: s.description.clone(),
            });
        }
    }
    // Repository.
    if let Some(repo) = &e.repository {
        let runs_in = match alias {
            Some(_) => format!("upstream root {}", owner.prefix.trim_end_matches('/')),
            None => "the model root".into(),
        };
        let mut view = RepoView { medium: repo.medium.clone(), place: None, path: None, count: None, notes: vec![], ops: vec![] };
        if repo.medium == "external" {
            view.notes.push("not read by adm: write through the store's own tools".into());
            if e.fields.is_empty() {
                view.notes.push("no fields declared: op get output is shown as is".into());
            }
        } else if let Some(place) = &repo.resolved_path {
            let ext = match repo.medium.as_str() {
                "jsonl" => String::new(),
                "markdown" => "/<id>.md".into(),
                _ => "/<id>.yaml".into(),
            };
            let how = match &repo.path {
                Some(p) => format!("path {p} →"),
                None => "path omitted →".into(),
            };
            view.place = Some(format!("{how} {}{place}{ext}", owner.prefix));
            view.path = Some(owner.abs(place).display().to_string());
            if let Some(w) = world {
                view.count = match alias {
                    None => w.own.count(&e.name).ok(),
                    Some(a) => w.upstream_index(a).ok().and_then(|ix| ix.count(&e.name).ok()),
                };
            }
        }
        for op in &repo.ops {
            let call = match (op.name.as_str(), &op.run) {
                ("get", Some(_)) => format!("adm read {qualified}/<id>"),
                ("get", None) => format!("adm read {qualified}/<id> (shows how the agent gets it)"),
                (_, Some(_)) => format!("adm op {qualified}.{} [args…]", op.name),
                (_, None) => "performed by the agent".into(),
            };
            view.ops.push(OpView { name: op.name.clone(), call, runs_in: op.run.as_ref().map(|_| runs_in.clone()) });
        }
        r.repository = Some(view);
    }
    let qualify = |t: &str| t.to_string();
    r.template = super::template::template(e, &qualify).map(|(language, text, note)| TemplateView { language, text, note });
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
    let slot = model.upstream(alias).ok_or_else(|| CmdError::result("not-found", format!("no upstream `{alias}` · adm brief")))?;
    let up = slot
        .model
        .as_deref()
        .map_err(|e| CmdError::cannot_run("upstream-unavailable", format!("upstream `{alias}` cannot be read: {e}")))?;
    r.kind = "upstream".into();
    r.head = Some(format!("upstream {alias} ({}) · {}", up.ir.model.title, slot.location));
    r.declared_at = Some(up.file_label());
    r.summary = Some(up.ir.model.summary.clone());
    if up.has_errors() {
        r.notes.push(format!("upstream has {} declaration errors: run adm check", up.error_count()));
    }
    let ix = world.and_then(|w| w.upstream_index(alias).ok());
    for el in &up.ir.elements {
        let item = match el {
            ir::Element::Entity(e) => {
                let medium = e.repository.as_ref().map(|x| x.medium.clone());
                let file = medium.as_deref().is_some_and(|m| m != "external");
                LatentItem {
                    head: head(up, e.span.start_line),
                    kind: "entity".into(),
                    name: e.name.clone(),
                    summary: Some(e.summary.clone()),
                    count: if file { ix.and_then(|i| i.count(&e.name).ok()) } else { None },
                    medium,
                    status: used_status(model, alias, &e.name),
                }
            }
            ir::Element::Service(s) => LatentItem {
                head: head(up, s.span.start_line),
                kind: "service".into(),
                name: s.name.clone(),
                summary: None,
                medium: None,
                count: None,
                status: used_status(model, alias, &s.name),
            },
            ir::Element::Policy(p) => LatentItem {
                head: head(up, p.span.start_line),
                kind: "policy".into(),
                name: p.name.clone(),
                summary: Some(p.summary.clone()),
                medium: None,
                count: None,
                status: format!("shared Policy · apply with \"use {alias}.{}\" inside an Entity", p.name),
            },
            ir::Element::Use(_) => continue, // the upstream's own upstream elements are not followed
        };
        r.map.push(item);
    }
    Ok(())
}

fn used_status(model: &Model, alias: &str, name: &str) -> String {
    match model.use_of(alias, name) {
        Some(_) => format!("used here as {alias}.{name}"),
        None => "not used here".into(),
    }
}
