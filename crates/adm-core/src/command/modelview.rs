//! `adm model <target>`: one element of the model (`spec/04` 2.1).

use super::brief::piece;
use super::world::World;
use super::{Anchor, CmdError, Context};
use crate::model::{Model, ir};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DeclPart {
    pub source: String,
    pub span: ir::Span,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct OutRef {
    pub field: String,
    /// The target root Entity in this model (`Trip`).
    pub target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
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

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct OpView {
    pub name: String,
    pub call: OpCall,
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

/// What kind of report `adm model` gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModelKind {
    Entity,
    Policy,
    Service,
    /// The target lives inside one or more Aggregate roots (`inside`).
    Redirect,
    /// No target was given.
    None,
}

/// Where a Policy applies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PolicyReach {
    /// In this model's `model` block.
    ModelWide,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Where the element is declared.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<ir::Span>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// For a redirect: the Aggregate roots the target is inside of.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub inside: Vec<String>,
    pub notes: Vec<super::Note>,
    pub declaration: Vec<DeclPart>,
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
    /// A Service's `run` command (when the Service has `run`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
}

impl ModelReport {
    fn new(ctx: &Context, target: &str, kind: ModelKind) -> Self {
        ModelReport {
            root: ctx.root_str(),
            anchor: ctx.anchor,
            target: target.into(),
            kind,
            name: None,
            title: None,
            span: None,
            summary: None,
            inside: vec![],
            notes: vec![],
            declaration: vec![],
            outgoing: None,
            incoming: None,
            methods: vec![],
            repository: None,
            template: None,
            reach: None,
            skill: None,
            run: None,
        }
    }
}

/// Where Entity-level policies live: their roots.
fn roots_with_policy<'m>(m: &'m Model, name: &str) -> Vec<&'m ir::Entity> {
    m.root_entities().filter(|e| e.policies.iter().any(|p| p.name == name)).collect()
}

/// Whether `rest` names an internal element of `root` (child Entity, field, choice option, Policy, Spec, method, op).
fn inside_entity(root: &ir::Entity, rest: &str) -> bool {
    if rest.is_empty() {
        return false;
    }
    if !rest.contains('.')
        && (root.policies.iter().any(|p| p.name == rest)
            || root.specs.iter().any(|s| s.name == rest)
            || root.methods.iter().any(|m| m.name == rest)
            || root.repository.as_ref().is_some_and(|r| r.ops.iter().any(|o| o.name == rest)))
    {
        return true;
    }
    if crate::model::path::resolve(root, rest).is_ok() {
        return true;
    }
    if let Some((field, option)) = rest.rsplit_once('.')
        && let Ok(resolved) = crate::model::path::resolve(root, field)
        && matches!(resolved.target, crate::model::path::Target::Field(f) if f.kind == "choice" && f.options.iter().any(|o| o.key == option))
    {
        return true;
    }
    false
}

pub fn run(ctx: &Context, target: Option<&str>) -> Result<ModelReport, CmdError> {
    let Some(target) = target else {
        return Ok(ModelReport::new(ctx, "", ModelKind::None));
    };
    let model = ctx.open()?;
    let world = if model.has_errors() { None } else { Some(World::open(&model)?) };
    let mut r = ModelReport::new(ctx, target, ModelKind::None);
    if let Some((head, rest)) = target.split_once('.') {
        if let Some(root) = model.entity(head)
            && inside_entity(root, rest)
        {
            r.kind = ModelKind::Redirect;
            r.name = Some(target.to_string());
            r.inside = vec![root.name.clone()];
            return Ok(r);
        }
        return Err(CmdError::result("not-found", format!("no element `{target}` · adm brief")));
    }
    element(&model, world.as_ref(), target, &mut r)?;
    if model.has_errors() && r.repository.is_some() {
        r.notes.push(super::Note::InstanceDataSkipped);
    }
    Ok(r)
}

/// One top-level element named `name` in `model`, or a redirect if it lives inside an Aggregate.
fn element(model: &Model, world: Option<&World>, name: &str, r: &mut ModelReport) -> Result<(), CmdError> {
    if let Some(e) = model.entity(name) {
        r.kind = ModelKind::Entity;
        entity(model, world, e, r);
        return Ok(());
    }
    if let Some(s) = model.services().find(|s| s.name == name) {
        r.kind = ModelKind::Service;
        r.name = Some(name.to_string());
        r.title = Some(s.title.clone());
        r.span = Some(s.span.clone());
        let pc = piece(model, &s.span);
        r.declaration.push(DeclPart { source: pc.source, span: pc.span });
        if let Some(sk) = &s.skill {
            r.skill =
                Some(ServiceSkill { skill_md: format!("{}/SKILL.md", sk.path.trim_end_matches('/')), description: sk.description.clone() });
        }
        if let Some(cmd) = &s.run {
            r.run = Some(cmd.clone());
        }
        return Ok(());
    }
    if let Some(p) = model.ir.model.policies.iter().find(|p| p.name == name) {
        r.kind = ModelKind::Policy;
        r.name = Some(name.to_string());
        r.title = Some(p.title.clone());
        r.span = Some(p.span.clone());
        let pc = piece(model, &p.span);
        r.declaration.push(DeclPart { source: pc.source, span: pc.span });
        r.reach = Some(PolicyReach::ModelWide);
        return Ok(());
    }
    let mut roots: Vec<&ir::Entity> = model.roots_containing(name);
    if roots.is_empty() {
        roots = roots_with_policy(model, name);
    }
    if !roots.is_empty() {
        r.kind = ModelKind::Redirect;
        r.name = Some(name.to_string());
        r.inside = roots.iter().map(|e| e.name.clone()).collect();
        return Ok(());
    }
    Err(CmdError::result("not-found", format!("no element `{name}` · adm brief")))
}

fn entity(model: &Model, world: Option<&World>, e: &ir::Entity, r: &mut ModelReport) {
    r.name = Some(e.name.clone());
    r.title = Some(e.title.clone());
    r.span = Some(e.span.clone());
    let own = piece(model, &e.span);
    r.declaration.push(DeclPart { source: own.source, span: own.span });
    // References.
    let mut outgoing = Vec::new();
    for (field, target) in ref_fields(e, "") {
        let decl = model.entity(&target);
        outgoing.push(OutRef { field, target, title: decl.map(|d| d.title.clone()), summary: decl.map(|d| d.summary.clone()) });
    }
    r.outgoing = Some(outgoing);
    let mut incoming = Vec::new();
    for other in model.root_entities() {
        for (field, target) in ref_fields(other, "") {
            if target == e.name {
                incoming.push(InRef { entity: other.name.clone(), field, title: other.title.clone() });
            }
        }
    }
    r.incoming = Some(incoming);
    // Skill and run methods.
    for m in &e.methods {
        if let Some(s) = &m.skill {
            r.methods.push(MethodView::Skill {
                name: m.name.clone(),
                skill_md: format!("{}/SKILL.md", s.path.trim_end_matches('/')),
                description: s.description.clone(),
            });
        } else if m.run.is_some() {
            r.methods.push(MethodView::Run { name: m.name.clone() });
        }
    }
    // Repository.
    if let Some(repo) = &e.repository {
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
            view.place = Some(format!("{place}{ext}"));
            view.path = Some(model.abs(place).display().to_string());
            if let Some(w) = world {
                match w.own.count(&e.name).map_err(|x| x.to_string()) {
                    Ok(n) => view.count = Some(n),
                    Err(message) => r.notes.push(super::Note::IndexUnavailable { message }),
                }
                if let Ok(unreadable) = w.own.unreadable_count(std::slice::from_ref(&e.name))
                    && unreadable > 0
                {
                    r.notes.push(super::Note::UnreadablePlaces { count: unreadable });
                }
            }
        }
        for op in &repo.ops {
            let (call, skill_md, description) = match (op.name.as_str(), &op.run, &op.skill) {
                ("get", Some(_), _) => (OpCall::Read, None, None),
                ("get", None, Some(sk)) => {
                    (OpCall::ReadSkill, Some(format!("{}/SKILL.md", sk.path.trim_end_matches('/'))), sk.description.clone())
                }
                ("get", None, None) => (OpCall::ReadShowsHow, None, None),
                (_, Some(_), _) => (OpCall::Run, None, None),
                (_, None, Some(sk)) => (OpCall::Skill, Some(format!("{}/SKILL.md", sk.path.trim_end_matches('/'))), sk.description.clone()),
                (_, None, None) => (OpCall::Agent, None, None),
            };
            view.ops.push(OpView { name: op.name.clone(), call, skill_md, description });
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
