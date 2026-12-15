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

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct MapItem {
    /// `entity`, `service`, `use_entity` or `use_service`.
    pub kind: String,
    /// The declaration head line as written (`entity Trip (여행)`).
    pub head: String,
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
    /// `SKILL.md` description of a Service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skill: Option<String>,
    /// Why something could not be shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BriefUpstream {
    pub alias: String,
    /// The `upstream` line as written.
    pub head: String,
    pub location: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_head: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub explore: String,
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
    /// The root as shown in text (`~` for the home folder).
    pub root_shown: String,
    pub declared_in: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_head: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// A syntax error: there is no map (`spec/04` 1.3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub syntax_error: Option<Diagnostic>,
    pub declaration_errors: usize,
    /// Instance counts are left out because the declarations do not hold (`spec/03` 0).
    pub instance_data_skipped: bool,
    pub map: Vec<MapItem>,
    pub policies: Vec<Piece>,
    pub upstreams: Vec<BriefUpstream>,
}

/// `~/x` for paths under the home folder.
pub fn shown(path: &std::path::Path, home: Option<&std::path::Path>) -> String {
    match home.and_then(|h| path.strip_prefix(h).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".into(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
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
        model_head: None,
        summary: None,
        syntax_error: None,
        declaration_errors: 0,
        instance_data_skipped: false,
        map: vec![],
        policies: vec![],
        upstreams: vec![],
    };
    let model = match Model::load(&ctx.root, &ctx.load) {
        Ok(m) => m,
        Err(LoadError::Syntax(d)) => {
            r.syntax_error = Some(d);
            return Ok(r);
        }
        Err(e) => return Err(CmdError::from_load(e)),
    };
    r.model_head = Some(head(&model, model.ir.model.span.start_line));
    r.summary = Some(model.ir.model.summary.clone());
    r.declaration_errors = model.error_count();
    r.instance_data_skipped = model.has_errors();
    // Counts come from the index only when the declarations hold.
    let world = if model.has_errors() { None } else { Some(World::open(&model)?) };
    for el in &model.ir.elements {
        match el {
            ir::Element::Entity(e) => {
                let medium = e.repository.as_ref().map(|x| x.medium.clone());
                let file = medium.as_deref().is_some_and(|m| m != "external");
                r.map.push(MapItem {
                    kind: "entity".into(),
                    head: head(&model, e.span.start_line),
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
                    count: if file { world.as_ref().and_then(|w| w.own.count(&e.name).ok()) } else { None },
                    upstream: None,
                    skill: None,
                    note: None,
                });
            }
            ir::Element::Service(s) => r.map.push(MapItem {
                kind: "service".into(),
                head: head(&model, s.span.start_line),
                name: s.name.clone(),
                title: s.title.clone(),
                summary: None,
                medium: None,
                place: None,
                path: None,
                count: None,
                upstream: None,
                skill: s.skill.description.clone(),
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
            head: head(&model, u.span.start_line),
            location: u.location.clone(),
            path: u.path.clone(),
            model_head: None,
            summary: None,
            explore: format!("adm model {}.", u.alias),
            policies: vec![],
            declaration_errors: 0,
            error: None,
        };
        match &slot.model {
            Ok(up) => {
                b.model_head = Some(head(up, up.ir.model.span.start_line));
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
        kind: if u.element == "service" { "use_service".into() } else { "use_entity".into() },
        head: head(model, u.span.start_line),
        name: u.target.clone(),
        title: u.title.clone().unwrap_or_default(),
        summary: u.summary.clone(),
        medium: None,
        place: None,
        path: None,
        count: None,
        upstream: Some(u.alias.clone()),
        skill: None,
        note: None,
    };
    let up = match model.upstream(&u.alias).map(|s| &s.model) {
        Some(Ok(m)) => m,
        Some(Err(e)) => {
            item.note = Some(format!("upstream {} cannot be read: {e}", u.alias));
            return item;
        }
        None => return item,
    };
    if let Some(e) = up.entity(&u.name) {
        item.medium = e.repository.as_ref().map(|x| x.medium.clone());
        if item.medium.as_deref().is_some_and(|m| m != "external") {
            item.place = place_text(e).map(|p| format!("{}/{p}", u_location(model, &u.alias)));
            item.path = e.repository.as_ref().and_then(|x| x.resolved_path.as_ref()).map(|p| up.abs(p).display().to_string());
            if up.has_errors() {
                item.note = Some(format!("upstream {} has declaration errors: run adm check", u.alias));
            } else if let Some(w) = world {
                item.count = w.upstream_index(&u.alias).ok().and_then(|ix| ix.count(&e.name).ok());
            }
        }
    } else if let Some(s) = up.services().find(|s| s.name == u.name) {
        item.skill = s.skill.description.clone();
    }
    item
}

fn u_location(model: &Model, alias: &str) -> String {
    model.upstream(alias).map(|s| s.location.trim_end_matches('/').to_string()).unwrap_or_default()
}
