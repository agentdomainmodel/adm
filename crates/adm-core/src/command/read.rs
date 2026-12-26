//! `adm read`: one instance in the Aggregate's view unit.

use super::{Anchor, CmdError, Context, locate, not_found};
use crate::diag::codes;
use crate::instance;
use crate::value::canon::{CEnt, CVal};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Child instances shown per kind and layer before the guard cuts.
pub const CHILD_GUARD: usize = 50;
/// Text output limit before the guard cuts.
pub const OUTPUT_GUARD: usize = 32 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Depth {
    N(u32),
    All,
}

impl std::str::FromStr for Depth {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        if s == "all" {
            return Ok(Depth::All);
        }
        s.parse::<u32>().map(Depth::N).map_err(|_| format!("--depth takes a number or `all`, not `{s}`"))
    }
}

#[derive(Debug, Clone)]
pub struct ReadArgs {
    pub address: String,
    pub inside: Option<String>,
    pub depth: Depth,
    pub offset: usize,
    pub limit: Option<usize>,
    pub all: bool,
}

/// A view of an instance: open layers in full, deeper layers by name only.
#[derive(Debug, Clone)]
pub struct View {
    pub fields: Vec<(String, CVal)>,
    pub kinds: Vec<ViewKind>,
}

#[derive(Debug, Clone)]
pub struct ViewKind {
    pub name: String,
    pub items: Vec<(String, ViewChild)>,
}

#[derive(Debug, Clone)]
pub enum ViewChild {
    Open(View),
    Collapsed(Collapsed),
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Collapsed {
    /// Fields with a value in the folded instance.
    pub fields: usize,
    /// Child instances by kind.
    pub children: BTreeMap<String, usize>,
    /// The command that opens it.
    #[serde(skip)]
    pub open: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Source {
    /// Instance file (`yaml`·`markdown`) or `jsonl` file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// The `op get` command run for an external store.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DepthInfo {
    pub shown: u32,
    pub max: u32,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ReadReport {
    pub root: String,
    pub anchor: Anchor,
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inside: Option<String>,
    pub entity: String,
    pub title: String,
    pub medium: String,
    pub source: Source,
    /// File modification time (`yaml`·`markdown` only), RFC 3339.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
    pub depth: DepthInfo,
    /// Canonical form of the shown part, typed by the declaration.
    pub data: Value,
    /// Folded child instances by place (`Day/day-2`).
    pub collapsed: BTreeMap<String, Collapsed>,
    /// Child kinds the guard or `--offset`·`--limit` cut.
    pub truncated: Vec<Truncation>,
    #[serde(skip)]
    pub view: Option<View>,
    /// Format problems of this instance's file or line: values the canonical form could not hold are not
    /// in `data`. `adm check <address>` lists them.
    #[serde(skip_serializing_if = "is_zero", default)]
    pub problems: usize,
    /// Body fields of a markdown instance, in declared order.
    #[serde(skip)]
    pub body: Vec<String>,
    #[serde(skip)]
    pub modified_local: Option<String>,
    #[serde(skip)]
    pub guard: bool,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

struct Builder<'a> {
    address: &'a str,
    depth: Depth,
    guard: bool,
    page: Option<(usize, Option<usize>)>,
    collapsed: BTreeMap<String, Collapsed>,
    truncated: Vec<Truncation>,
}

/// One child kind shown in part.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Truncation {
    /// The child kind (`Day`).
    pub kind: String,
    /// The place it is in (`Day/day-1`); empty at the top of the shown part.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inside: String,
    /// First and last shown, counted from 1; `shown_from` is greater than `shown_to` when none is shown.
    pub shown_from: usize,
    pub shown_to: usize,
    pub total: usize,
    /// The offset of the next page, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<usize>,
    /// Whether the next page is read with `--offset` alone (the outermost shown kinds) or with
    /// `adm read <address> <inside>/<kind> --offset`.
    pub next_by_place: bool,
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

impl Builder<'_> {
    fn view(&mut self, e: &CEnt, loc: &str, level: u32, outermost: bool) -> View {
        let mut kinds = Vec::new();
        for k in &e.kinds {
            let total = k.items.len();
            let (start, take) = match (outermost, self.page) {
                (true, Some((off, lim))) => (off.min(total), lim.unwrap_or(if self.guard { CHILD_GUARD } else { total })),
                _ => (0, if self.guard { CHILD_GUARD } else { total }),
            };
            let end = (start + take).min(total);
            if start > 0 || end < total {
                // Nothing in the range (an offset past the end, --limit 0): no next page is offered
                // unless this page moved forward.
                self.truncated.push(Truncation {
                    kind: k.name.clone(),
                    inside: loc.to_string(),
                    shown_from: start + 1,
                    shown_to: end,
                    total,
                    next_offset: (end < total && end > start).then_some(end),
                    next_by_place: !outermost,
                });
            }
            let mut items = Vec::new();
            for c in &k.items[start..end] {
                let place = join(loc, &format!("{}/{}", k.name, c.id));
                let open = match self.depth {
                    Depth::All => true,
                    Depth::N(d) => level < d,
                };
                if open {
                    items.push((c.id.clone(), ViewChild::Open(self.view(&c.ent, &place, level + 1, false))));
                } else {
                    let info = Collapsed {
                        fields: c.ent.fields.len(),
                        children: c.ent.kinds.iter().map(|k| (k.name.clone(), k.items.len())).collect(),
                        open: format!("adm read {} {place}", self.address),
                    };
                    self.collapsed.insert(place, info.clone());
                    items.push((c.id.clone(), ViewChild::Collapsed(info)));
                }
            }
            kinds.push(ViewKind { name: k.name.clone(), items });
        }
        View { fields: e.fields.iter().map(|f| (f.key.clone(), f.val.clone())).collect(), kinds }
    }
}

fn join(a: &str, b: &str) -> String {
    if a.is_empty() { b.to_string() } else { format!("{a}/{b}") }
}

impl Collapsed {
    /// `2 fields, Stop ×3 · adm read Trip/osaka-2026 Day/day-2`
    pub fn summary(&self) -> String {
        let mut parts = vec![plural(self.fields, "field", "fields")];
        parts.extend(self.children.iter().map(|(k, n)| format!("{k} ×{n}")));
        format!("{} · {}", parts.join(", "), self.open)
    }
}

impl View {
    /// Canonical JSON of the shown part (folded children are left out).
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        for (k, v) in &self.fields {
            m.insert(k.clone(), v.to_json());
        }
        for k in &self.kinds {
            let mut items = Map::new();
            for (id, c) in &k.items {
                if let ViewChild::Open(v) = c {
                    items.insert(id.clone(), v.to_json());
                }
            }
            m.insert(k.name.clone(), Value::Object(items));
        }
        Value::Object(m)
    }
}

/// Local wall-clock time of a modification time: `2026-12-14T10:22`.
fn local_minute(ms: i64) -> Option<(String, String)> {
    let ts = jiff::Timestamp::from_millisecond(ms).ok()?;
    let z = jiff::ZonedDateTime::new(ts, jiff::tz::TimeZone::system());
    Some((z.strftime("%Y-%m-%dT%H:%M").to_string(), z.strftime("%Y-%m-%dT%H:%M:%S%:z").to_string()))
}

/// Select the starting node for `adm read <address> [inside]`:
/// - `None`: the root instance.
/// - Even segments (`Day/day-1`, `Day/day-1/Stop/namba`): that child instance.
/// - Odd segments (`Day`, `Day/day-1/Stop`): one child kind inside the root or inside a parent child instance.
fn select_inside(root: &CEnt, inside: Option<&str>, address: &str) -> Result<(CEnt, String, bool), CmdError> {
    let Some(place) = inside else {
        return Ok((root.clone(), String::new(), false));
    };
    let missing = || CmdError::result("not-found", format!("not found: {address} › {place} · adm read {address} --depth 0"));
    let parts: Vec<&str> = place.split('/').collect();
    if parts.len().is_multiple_of(2) {
        let child = root.child(place).ok_or_else(missing)?;
        Ok((child.clone(), place.to_string(), false))
    } else {
        let (kind_name, parent_parts) = parts.split_last().ok_or_else(missing)?;
        let parent_loc = parent_parts.join("/");
        let parent = if parent_loc.is_empty() { root } else { root.child(&parent_loc).ok_or_else(missing)? };
        let k = parent.kind(kind_name).cloned().ok_or_else(missing)?;
        Ok((CEnt { fields: vec![], kinds: vec![k] }, parent_loc, true))
    }
}

pub fn run(ctx: &Context, args: &ReadArgs) -> Result<ReadReport, CmdError> {
    let model = ctx.open_strict()?;
    let world = super::world::World::open(&model)?;
    let loc = locate(&model, &args.address)?;
    let decl = loc.entity;
    let repo = decl.repository.as_ref().map(|r| r.medium.clone()).unwrap_or_default();
    let address = loc.addr.to_string();
    if repo == "external" {
        return external(ctx, &model, &loc, &address, args);
    }
    let found = match world.find(&loc.addr)? {
        Some(row) => row,
        None => {
            if let Some((u, is_jsonl_lines)) =
                world.own.unreadable_blocking_target(decl, &loc.addr.id).map_err(|e| CmdError::cannot_run("index-error", e.to_string()))?
            {
                let msg = if is_jsonl_lines {
                    format!("cannot confirm {}: `{}` has unreadable lines · run adm check", loc.addr, u.path)
                } else {
                    format!("cannot read {}: `{}` ({}) · run adm check", loc.addr, u.path, u.message)
                };
                return Err(CmdError::result(codes::PARSE_ERROR, msg));
            }
            return Err(not_found(&loc.addr));
        }
    };
    let read = instance::read_row(&model, decl, &found);
    // What could not be read is not "nothing": a file that does not parse has no body to show.
    let parse_failed = read.instances.first().is_none_or(|i| i.unparsed);
    if parse_failed && let Some(d) = read.diags.iter().find(|d| d.is_error()) {
        let col = d.col.map(|c| format!(":{c}")).unwrap_or_default();
        return Err(CmdError::result(
            codes::PARSE_ERROR,
            format!("parse error {}:{}{col} {} · fix the file first", d.file, d.line, d.message),
        ));
    }
    let mut problems = read.diags.len();
    if repo == "jsonl" {
        problems += world
            .own
            .duplicate_id_problems(&found.path, &loc.addr.id)
            .map_err(|e| CmdError::cannot_run("index-error", e.to_string()))?
            .len();
    }
    let Some(inst) = read.instances.into_iter().next() else { return Err(not_found(&loc.addr)) };
    // Where to start: the root, a child instance, or one child kind (at root or inside a child).
    let (start, base_loc, kind_only) = select_inside(&inst.data, args.inside.as_deref(), &address)?;
    let page = (args.offset > 0 || args.limit.is_some()).then_some((args.offset, args.limit));
    let addr_for_view = address.clone();
    let mut b =
        Builder { address: &addr_for_view, depth: args.depth, guard: !args.all, page, collapsed: BTreeMap::new(), truncated: vec![] };
    let mut view = b.view(&start, &base_loc, 0, true);
    if kind_only {
        view.fields.clear();
    }
    let max = start.depth();
    let shown = match args.depth {
        Depth::All => max,
        Depth::N(d) => d.min(max),
    };
    let times = inst.mtime_ms.and_then(local_minute);
    let body = decl.repository.as_ref().map(|r| r.body.clone()).unwrap_or_default();
    Ok(ReadReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        address,
        inside: args.inside.clone(),
        entity: loc.addr.entity.clone(),
        title: decl.title.clone(),
        medium: repo,
        source: Source { file: Some(inst.file.clone()), line: inst.line, command: None },
        modified: times.as_ref().map(|t| t.1.clone()),
        depth: DepthInfo { shown, max },
        data: view.to_json(),
        collapsed: b.collapsed,
        truncated: b.truncated,
        view: Some(view),
        problems,
        body,
        modified_local: times.map(|t| t.0),
        guard: !args.all,
    })
}

/// `adm read` of an external instance: run its `op get` and show the result the same way.
fn external(
    ctx: &Context,
    model: &crate::model::Model,
    loc: &super::Located,
    address: &str,
    args: &ReadArgs,
) -> Result<ReadReport, CmdError> {
    use crate::instance::external::{Got, get, get_command};
    let decl = loc.entity;
    let command = get_command(decl, &loc.addr.id);
    let (json, data, problems) = match get(model, decl, address, &loc.addr.id, false) {
        Got::Found { json, data, problems } => (json, data, problems),
        Got::Missing => return Err(CmdError::result("not-found", format!("not found: {address} · op get returned null"))),
        Got::Agent(d) => return Err(CmdError::result("agent-activity", format!("get is performed by the agent: {d}"))),
        Got::Skill { skill_md, description } => {
            let msg = match description {
                Some(d) => format!("get is a Skill: {skill_md} · {d}"),
                None => format!("get is a Skill: {skill_md}"),
            };
            return Err(CmdError::result("agent-activity", msg));
        }
        Got::Failed(why) => return Err(CmdError::failed("run-failed", why)),
    };
    let mut report = ReadReport {
        root: ctx.root_str(),
        anchor: ctx.anchor,
        address: address.to_string(),
        inside: args.inside.clone(),
        entity: loc.addr.entity.clone(),
        title: decl.title.clone(),
        medium: "external".into(),
        source: Source { file: None, line: None, command },
        modified: None,
        depth: DepthInfo { shown: 0, max: 0 },
        data: json,
        collapsed: BTreeMap::new(),
        truncated: vec![],
        view: None,
        problems: problems.len(),
        body: vec![],
        modified_local: None,
        guard: !args.all,
    };
    if let Some(data) = data {
        let (start, base_loc, kind_only) = select_inside(&data, args.inside.as_deref(), address)?;
        let page = (args.offset > 0 || args.limit.is_some()).then_some((args.offset, args.limit));
        let mut b = Builder { address, depth: args.depth, guard: !args.all, page, collapsed: BTreeMap::new(), truncated: vec![] };
        let mut view = b.view(&start, &base_loc, 0, true);
        if kind_only {
            view.fields.clear();
        }
        let max = start.depth();
        report.depth = DepthInfo {
            shown: match args.depth {
                Depth::All => max,
                Depth::N(d) => d.min(max),
            },
            max,
        };
        report.data = view.to_json();
        report.collapsed = b.collapsed;
        report.truncated = b.truncated;
        report.view = Some(view);
    }
    Ok(report)
}

/// Every layer of an instance opened: the shape a file is written in (`adm import`).
pub fn full_view(e: &CEnt) -> View {
    let mut b = Builder { address: "", depth: Depth::All, guard: false, page: None, collapsed: BTreeMap::new(), truncated: vec![] };
    b.view(e, "", 0, true)
}
