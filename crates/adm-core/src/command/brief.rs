//! `adm brief`: the entry map of a session (`spec/04` 1).

use super::world::World;
use super::{Anchor, CmdError, Context};
use crate::diag::Diagnostic;
use crate::model::{LoadError, MODEL_FILE, Model, ir};
use schemars::JsonSchema;
use serde::Serialize;

/// A declaration piece as written, with its place.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Piece {
    pub source: String,
    pub span: ir::Span,
}

/// What a map line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MapKind {
    Entity,
    Service,
    UseEntity,
    UseService,
}

/// Why a used upstream element is shown without its data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MapNote {
    /// The upstream cannot be opened.
    UpstreamUnreadable { alias: String, message: String },
    /// The upstream has declaration errors: its instances are not counted.
    UpstreamDeclarationErrors { alias: String },
    /// The upstream's index cannot be read: its instances are not counted.
    IndexUnavailable { alias: String, message: String },
}

impl MapNote {
    pub fn text(&self) -> String {
        match self {
            MapNote::UpstreamUnreadable { alias, message } => format!("upstream {alias} cannot be read: {message}"),
            MapNote::UpstreamDeclarationErrors { alias } => format!("upstream {alias} has declaration errors: run adm check"),
            MapNote::IndexUnavailable { alias, message } => format!("instance data of upstream {alias} cannot be read: {message}"),
        }
    }
}

/// How a Service on the brief map is performed (`spec/04` 1.2).
#[derive(Debug, Clone, Serialize, JsonSchema)]
#[serde(tag = "form", rename_all = "snake_case")]
pub enum ServiceBrief {
    Skill {
        skill_md: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },
    Run {
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },
    Prose {
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },
}

/// A named element shown by its title.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Titled {
    pub name: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct MapItem {
    pub kind: MapKind,
    /// The declaration head line as written (`entity Trip (여행)`), and where it is.
    pub source: String,
    pub span: ir::Span,
    pub name: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub medium: Option<String>,
    /// Instance place as shown in text (relative to the model root, or the upstream location).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// Instance place resolved to an absolute path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream: Option<String>,
    /// How a Service is performed (skill, run or prose).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<ServiceBrief>,
    /// Policies that apply to an Entity (shared ones it uses, then its own), by title: signposts
    /// that `adm model` unfolds in full (`spec/04` 1.2).
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub policies: Vec<Titled>,
    /// Methods of an Entity, by title.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub methods: Vec<Titled>,
    /// Why something could not be shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<MapNote>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BriefUpstream {
    pub alias: String,
    /// The `upstream` line as written, and where it is.
    pub source: String,
    pub span: ir::Span,
    pub location: String,
    pub path: String,
    /// The upstream's `model` head line as written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The upstream's model-wide policies: they apply here too (`spec/01` 6).
    pub policies: Vec<Piece>,
    pub declaration_errors: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BriefReport {
    pub root: String,
    pub anchor: Anchor,
    /// The root as the text output shows it (`~` for the home folder).
    #[serde(skip)]
    pub root_shown: String,
    pub declared_in: String,
    /// The `model` head line as written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The declaration file holds nothing yet: there is no map until the first model is designed.
    pub model_declared: bool,
    /// A syntax error: there is no map (`spec/04` 1.3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub syntax_error: Option<Diagnostic>,
    pub declaration_errors: usize,
    /// Number of `deprecated-*` declaration warnings in this model.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub deprecation_warnings: usize,
    /// Instance counts are left out because the declarations do not hold (`spec/03` 0).
    pub instance_data_skipped: bool,
    pub map: Vec<MapItem>,
    pub policies: Vec<Piece>,
    pub upstreams: Vec<BriefUpstream>,
    /// The adm block in the root's `AGENTS.md`, when there is one (`spec/04` 1.5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agents_block: Option<AgentsBlock>,
    /// The working rules, when asked for with the brief (`adm brief --with-rules`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<String>,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// The revision of the `AGENTS.md` adm block, beside the one this adm writes.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct AgentsBlock {
    pub revision: u32,
    pub current: u32,
}

/// `~/x` for paths under the home folder.
pub fn shown(path: &std::path::Path, home: Option<&std::path::Path>) -> String {
    match home.and_then(|h| path.strip_prefix(h).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".into(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// The span of one line of a model file.
pub fn line_span(m: &Model, line: u32) -> ir::Span {
    ir::Span { file: m.file_label(), start_line: line, end_line: line }
}

/// A declaration head line as written, without its opening `{`.
pub fn head(m: &Model, line: u32) -> String {
    let l = m.source_lines(line, line);
    let t = l.trim();
    t.strip_suffix('{').map(str::trim_end).unwrap_or(t).to_string()
}

pub fn piece(m: &Model, span: &ir::Span) -> Piece {
    Piece { source: super::check::dedent(&m.source_lines(span.start_line, span.end_line)), span: span.clone() }
}

/// Place of a file-medium Entity in text: `adm_instances/Trip/` or `adm_instances/Log.jsonl`.
pub fn place_text(e: &ir::Entity) -> Option<String> {
    let r = e.repository.as_ref()?;
    let p = r.resolved_path.as_ref()?;
    Some(if r.medium == "jsonl" { p.clone() } else { format!("{p}/") })
}

pub fn run(ctx: &Context) -> Result<BriefReport, CmdError> {
    let mut r = BriefReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        root_shown: shown(&ctx.root, ctx.load.home.as_deref()),
        declared_in: MODEL_FILE.into(),
        model_source: None,
        summary: None,
        model_declared: true,
        syntax_error: None,
        declaration_errors: 0,
        deprecation_warnings: 0,
        instance_data_skipped: false,
        map: vec![],
        policies: vec![],
        upstreams: vec![],
        agents_block: crate::guide::block_revision(&ctx.root)
            .map(|revision| AgentsBlock { revision, current: crate::guide::AGENTS_BLOCK_REVISION }),
        rules: None,
    };
    let model = match Model::load(&ctx.root, &ctx.load) {
        Ok(m) => m,
        Err(LoadError::Syntax(d)) => {
            r.syntax_error = Some(d);
            return Ok(r);
        }
        Err(LoadError::Undeclared(_)) => {
            r.model_declared = false;
            return Ok(r);
        }
        Err(e) => return Err(CmdError::from_load(e)),
    };
    r.model_source = Some(head(&model, model.ir.model.span.start_line));
    r.summary = Some(model.ir.model.summary.clone());
    r.declaration_errors = model.error_count();
    r.deprecation_warnings = model.diagnostics.iter().filter(|d| d.is_deprecation()).count();
    r.instance_data_skipped = model.has_errors();
    // Counts come from the index only when the declarations hold.
    let world = if model.has_errors() { None } else { Some(World::open(&model)?) };
    for el in &model.ir.elements {
        match el {
            ir::Element::Entity(e) => {
                let medium = e.repository.as_ref().map(|x| x.medium.clone());
                let file = medium.as_deref().is_some_and(|m| m != "external");
                r.map.push(MapItem {
                    kind: MapKind::Entity,
                    source: head(&model, e.span.start_line),
                    span: line_span(&model, e.span.start_line),
                    name: e.name.clone(),
                    title: e.title.clone(),
                    summary: Some(e.summary.clone()),
                    medium,
                    place: if file { place_text(e) } else { None },
                    path: if file {
                        e.repository.as_ref().and_then(|x| x.resolved_path.as_ref()).map(|p| model.abs(p).display().to_string())
                    } else {
                        None
                    },
                    count: match (&world, file) {
                        (Some(w), true) => Some(w.own.count(&e.name).map_err(|x| CmdError::cannot_run("index-error", x.to_string()))?),
                        _ => None,
                    },
                    upstream: None,
                    service: None,
                    policies: titles(e.applied_policies.iter().chain(&e.policies)),
                    methods: method_titles(e.methods.iter()),
                    note: None,
                });
            }
            ir::Element::Service(s) => r.map.push(MapItem {
                kind: MapKind::Service,
                source: head(&model, s.span.start_line),
                span: line_span(&model, s.span.start_line),
                name: s.name.clone(),
                title: s.title.clone(),
                summary: None,
                medium: None,
                place: None,
                path: None,
                count: None,
                upstream: None,
                service: Some(service_brief(&model, s)),
                policies: vec![],
                methods: vec![],
                note: None,
            }),
            ir::Element::Use(u) => r.map.push(use_item(&model, world.as_ref(), u)),
            ir::Element::Policy(_) => {} // shared policies are not on the map (`spec/04` 1.2)
        }
    }
    r.policies = model.ir.model.policies.iter().map(|p| piece(&model, &p.span)).collect();
    for (u, slot) in model.ir.model.upstreams.iter().zip(&model.upstreams) {
        let mut b = BriefUpstream {
            alias: u.alias.clone(),
            source: head(&model, u.span.start_line),
            span: line_span(&model, u.span.start_line),
            location: u.location.clone(),
            path: u.path.clone(),
            model_source: None,
            summary: None,
            policies: vec![],
            declaration_errors: 0,
            error: None,
        };
        match &slot.model {
            Ok(up) => {
                b.model_source = Some(head(up, up.ir.model.span.start_line));
                b.summary = Some(up.ir.model.summary.clone());
                b.policies = up.ir.model.policies.iter().map(|p| piece(up, &p.span)).collect();
                b.declaration_errors = up.error_count();
            }
            Err(e) => b.error = Some(e.to_string()),
        }
        r.upstreams.push(b);
    }
    Ok(r)
}

fn use_item(model: &Model, world: Option<&World>, u: &ir::UseElement) -> MapItem {
    let mut item = MapItem {
        kind: if u.element == ir::UseKind::Service { MapKind::UseService } else { MapKind::UseEntity },
        source: head(model, u.span.start_line),
        span: line_span(model, u.span.start_line),
        name: u.target.clone(),
        title: u.title.clone().unwrap_or_default(),
        summary: u.summary.clone(),
        medium: None,
        place: None,
        path: None,
        count: None,
        upstream: Some(u.alias.clone()),
        service: None,
        policies: vec![],
        methods: vec![],
        note: None,
    };
    let up = match model.upstream(&u.alias).map(|s| &s.model) {
        Some(Ok(m)) => m,
        Some(Err(e)) => {
            item.note = Some(MapNote::UpstreamUnreadable { alias: u.alias.clone(), message: e.to_string() });
            return item;
        }
        None => return item,
    };
    if let Some(e) = up.entity(&u.name) {
        // The upstream's own, then what this model adds in its `use` block (`spec/01` 6).
        item.policies = titles(e.applied_policies.iter().chain(&e.policies).chain(&u.applied_policies).chain(&u.policies));
        item.methods = method_titles(e.methods.iter().chain(&u.methods));
        item.medium = e.repository.as_ref().map(|x| x.medium.clone());
        if item.medium.as_deref().is_some_and(|m| m != "external") {
            item.place = place_text(e).map(|p| format!("{}/{p}", u_location(model, &u.alias)));
            item.path = e.repository.as_ref().and_then(|x| x.resolved_path.as_ref()).map(|p| up.abs(p).display().to_string());
            if up.has_errors() {
                item.note = Some(MapNote::UpstreamDeclarationErrors { alias: u.alias.clone() });
            } else if let Some(w) = world {
                match w.upstream_index(&u.alias).and_then(|ix| ix.count(&e.name).map_err(|x| x.to_string())) {
                    Ok(n) => item.count = Some(n),
                    Err(message) => item.note = Some(MapNote::IndexUnavailable { alias: u.alias.clone(), message }),
                }
            }
        }
    } else if let Some(s) = up.services().find(|s| s.name == u.name) {
        item.service = Some(service_brief(up, s));
    }
    item
}

fn service_brief(owner: &Model, s: &ir::Service) -> ServiceBrief {
    if let Some(sk) = &s.skill {
        ServiceBrief::Skill {
            skill_md: format!("{}{}/SKILL.md", owner.prefix, sk.path.trim_end_matches('/')),
            description: sk.description.clone(),
        }
    } else if s.run.is_some() {
        ServiceBrief::Run { description: s.description.clone() }
    } else {
        ServiceBrief::Prose { description: s.description.clone() }
    }
}

fn titles<'a>(policies: impl Iterator<Item = &'a ir::Policy>) -> Vec<Titled> {
    policies.map(|p| Titled { name: p.name.clone(), title: p.title.clone() }).collect()
}

fn method_titles<'a>(methods: impl Iterator<Item = &'a ir::Method>) -> Vec<Titled> {
    methods.map(|m| Titled { name: m.name.clone(), title: m.title.clone() }).collect()
}

fn u_location(model: &Model, alias: &str) -> String {
    model.upstream(alias).map(|s| s.location.trim_end_matches('/').to_string()).unwrap_or_default()
}
