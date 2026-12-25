//! `adm brief`: the entry map of a session (`spec/04` 1).

use super::world::World;
use super::{Anchor, CmdError, Context};
pub use crate::awareness::{AwarenessModel, AwarenessTarget, AwarenessTargetKind};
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
    /// Instance place as shown in text (relative to the model root).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// Instance place resolved to an absolute path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// How a Service is performed (skill, run or prose).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<ServiceBrief>,
    /// Policies of an Entity, by title: signposts that `adm model` unfolds in full (`spec/04` 1.2).
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub policies: Vec<Titled>,
    /// Methods of an Entity, by title.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub methods: Vec<Titled>,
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
    /// Computed facts, such as unreadable places skipped while counting instances.
    pub notes: Vec<super::Note>,
    pub map: Vec<MapItem>,
    pub policies: Vec<Piece>,
    /// Total number of `.admaware` warnings (`0` omitted from JSON).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub awareness_warnings: usize,
    /// Present when `.admaware` itself exists but cannot be read or decoded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub awareness_error: Option<String>,
    /// Other models' targets listed in `.admaware` (empty when absent or none).
    pub awareness: Vec<AwarenessModel>,
    /// Number of `.admaware` warnings not already shown inline (text output only).
    #[serde(skip)]
    pub hidden_awareness_warnings: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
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
        notes: vec![],
        map: vec![],
        policies: vec![],
        awareness_warnings: 0,
        awareness_error: None,
        awareness: vec![],
        hidden_awareness_warnings: 0,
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
    let mut file_entities = Vec::new();
    for el in &model.ir.elements {
        match el {
            ir::Element::Entity(e) => {
                let medium = e.repository.as_ref().map(|x| x.medium.clone());
                let file = medium.as_deref().is_some_and(|m| m != "external");
                if file {
                    file_entities.push(e.name.clone());
                }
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
                    service: None,
                    policies: titles(e.policies.iter()),
                    methods: method_titles(e.methods.iter()),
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
                service: Some(service_brief(s)),
                policies: vec![],
                methods: vec![],
            }),
        }
    }
    if let Some(w) = &world {
        let unreadable = w.own.unreadable_count(&file_entities).map_err(|x| CmdError::cannot_run("index-error", x.to_string()))?;
        if unreadable > 0 {
            r.notes.push(super::Note::UnreadablePlaces { count: unreadable });
        }
    }
    r.policies = model.ir.model.policies.iter().map(|p| piece(&model, &p.span)).collect();
    let aw = crate::awareness::evaluate(&ctx.root, &ctx.load);
    r.awareness_warnings = aw.diagnostics.len();
    r.awareness_error = aw.file_error;
    r.awareness = aw.models;
    r.hidden_awareness_warnings = aw.hidden_warnings;
    Ok(r)
}

fn service_brief(s: &ir::Service) -> ServiceBrief {
    if let Some(sk) = &s.skill {
        ServiceBrief::Skill { skill_md: format!("{}/SKILL.md", sk.path.trim_end_matches('/')), description: sk.description.clone() }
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
