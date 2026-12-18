//! Layer 1: declaration checks (`spec/03` 4.1, `spec/01` 8.5).

use super::{Model, path, read_skill};
use crate::diag::{Diagnostic, codes};
use crate::layout;
use crate::syntax::ast::{self, Pos};
use std::collections::{BTreeMap, BTreeSet, HashMap};

struct Ck<'a> {
    m: &'a Model,
    file: String,
    out: Vec<Diagnostic>,
    /// `upstream` lines whose model cannot be opened (isolated, not local errors).
    unopened: Vec<Diagnostic>,
    with_upstreams: bool,
}

/// Layer 1: the own model's diagnostics, and the upstreams that cannot be opened.
pub(super) fn check(m: &Model, with_upstreams: bool) -> (Vec<Diagnostic>, Vec<Diagnostic>) {
    let mut c = Ck { m, file: m.file_label(), out: Vec::new(), unopened: Vec::new(), with_upstreams };
    c.model_block();
    c.top_names();
    for item in &m.ast.items {
        match item {
            ast::TopItem::Entity(e) => c.entity(e, true),
            ast::TopItem::Policy(p) => c.policy(p),
            ast::TopItem::Service(s) => c.activity(s, "service"),
            ast::TopItem::Use(u) => c.use_top(u),
        }
    }
    c.policy_uses();
    c.ref_cycles();
    c.places();
    (c.out, c.unopened)
}

impl<'a> Ck<'a> {
    fn err(&mut self, code: &str, pos: Pos, msg: impl Into<String>) {
        self.out.push(Diagnostic::error(code, self.file.clone(), pos.line, Some(pos.col), msg));
    }

    fn line_err(&mut self, code: &str, line: u32, msg: impl Into<String>) {
        self.out.push(Diagnostic::error(code, self.file.clone(), line, None, msg));
    }

    /// Exactly one / at most one of a slot (`spec/01` 8.5).
    fn count<T>(&mut self, items: &[T], pos_of: impl Fn(&T) -> Pos, at: Pos, slot: &str, what: &str, required: bool) {
        if required && items.is_empty() {
            self.err(codes::SLOT_MISSING, at, format!("{what} needs `{slot}`"));
        }
        if items.len() > 1 {
            let p = pos_of(&items[1]);
            self.err(codes::SLOT_DUPLICATE, p, format!("{what} has more than one `{slot}`"));
        }
    }

    fn texts(&mut self, items: &[ast::Text], at: Pos, slot: &str, what: &str, required: bool) {
        self.count(items, |t| t.pos, at, slot, what, required);
    }

    fn model_block(&mut self) {
        let mb = &self.m.ast.model;
        self.texts(&mb.summary, mb.name.pos, "summary", "the model block", true);
        let mut aliases = BTreeSet::new();
        for (u, slot) in mb.upstreams.iter().zip(&self.m.upstreams) {
            if !aliases.insert(u.alias.value.clone()) {
                self.err(codes::NAME_DUPLICATE, u.alias.pos, format!("upstream alias `{}` is declared twice", u.alias.value));
            }
            if let Err(super::LoadError::SelfUpstream(_)) = &slot.model {
                self.err(codes::UPSTREAM_INVALID, u.location.pos, "a model cannot register itself as an upstream");
                continue;
            }
            if !self.with_upstreams {
                continue;
            }
            match &slot.model {
                Ok(_) | Err(super::LoadError::SelfUpstream(_)) => {}
                // An upstream that cannot be opened is isolated: shown by `adm check` at its line, never
                // counted as a local declaration error (`spec/03` 0, `D117`).
                Err(super::LoadError::NoModel(p)) => self.unopened.push(Diagnostic::error(
                    codes::UPSTREAM_INVALID,
                    self.file.clone(),
                    u.location.pos.line,
                    Some(u.location.pos.col),
                    format!("no model root at {}: .adm/model.adm is missing", p.display()),
                )),
                Err(super::LoadError::Syntax(_)) => {} // the upstream's own syntax error is reported
                Err(e) => self.unopened.push(Diagnostic::error(
                    codes::UPSTREAM_INVALID,
                    self.file.clone(),
                    u.location.pos.line,
                    Some(u.location.pos.col),
                    format!("upstream `{}` cannot be read: {e}", u.alias.value),
                )),
            }
        }
        for p in &mb.policies {
            self.policy(p);
        }
    }

    /// Model-level names: root Entities, Services, model-level Policies (`spec/01` 2).
    fn top_names(&mut self) {
        let mut seen: HashMap<String, &str> = HashMap::new();
        let mut file_media: HashMap<String, String> = HashMap::new();
        let mut uses = BTreeSet::new();
        let mut names: Vec<(&ast::Word, &str, bool)> = Vec::new();
        for p in &self.m.ast.model.policies {
            names.push((&p.name, "Policy", false));
        }
        for item in &self.m.ast.items {
            match item {
                ast::TopItem::Entity(e) => {
                    let file = e.repositories.first().is_none_or(|r| r.medium.is_file());
                    names.push((&e.name, "Entity", file));
                }
                ast::TopItem::Policy(p) => names.push((&p.name, "Policy", false)),
                ast::TopItem::Service(s) => names.push((&s.name, "Service", false)),
                ast::TopItem::Use(u) => {
                    if !uses.insert(u.target.value.clone()) {
                        self.err(codes::NAME_DUPLICATE, u.target.pos, format!("`use {}` is declared twice", u.target.value));
                    }
                }
            }
        }
        for (w, kind, file) in names {
            if let Some(prev) = seen.get(&w.value) {
                self.err(codes::NAME_DUPLICATE, w.pos, format!("`{}` is already declared as a {prev} in this model", w.value));
                if kind != "Entity" || *prev == "Entity" {
                    continue;
                }
            }
            seen.entry(w.value.clone()).or_insert(kind);
            if file {
                let lower = w.value.to_lowercase();
                if let Some(prev) = file_media.get(&lower) {
                    self.err(
                        codes::NAME_DUPLICATE,
                        w.pos,
                        format!("`{}` differs from Entity `{prev}` only in case: their files would collide", w.value),
                    );
                } else {
                    file_media.insert(lower, w.value.clone());
                }
            }
        }
    }

    fn policy(&mut self, p: &ast::PolicyBlock) {
        let what = format!("policy `{}`", p.name.value);
        self.texts(&p.summary, p.name.pos, "summary", &what, true);
        self.texts(&p.rule, p.name.pos, "rule", &what, true);
        self.texts(&p.rationale, p.name.pos, "rationale", &what, true);
    }

    fn entity(&mut self, e: &ast::EntityBlock, root: bool) {
        let what = format!("entity `{}`", e.name.value);
        self.texts(&e.summary, e.name.pos, "summary", &what, true);
        self.texts(&e.identity, e.name.pos, "identity", &what, true);
        if root {
            self.count(&e.repositories, |r| r.medium_pos, e.name.pos, "repository", &what, true);
        } else {
            let only = |p: Pos, item: &str| (p, item.to_string());
            let mut extra: Vec<(Pos, String)> = Vec::new();
            extra.extend(e.repositories.iter().map(|r| only(r.medium_pos, "repository")));
            extra.extend(e.invariants.iter().map(|t| only(t.pos, "invariant")));
            extra.extend(e.uses.iter().map(|w| only(w.pos, "use")));
            extra.extend(e.policies.iter().map(|p| only(p.name.pos, "policy")));
            extra.extend(e.specs.iter().map(|s| only(s.name.pos, "spec")));
            extra.extend(e.methods.iter().map(|m| only(m.name.pos, "method")));
            for (p, item) in extra {
                self.err(
                    codes::ROOT_ONLY_ITEM,
                    p,
                    format!("`{item}` belongs to the Aggregate root: entity `{}` is inside a boundary", e.name.value),
                );
            }
        }
        // Names inside the Entity block share one scope (including repository ops, `spec/01` 2).
        let mut seen: BTreeMap<String, &str> = BTreeMap::new();
        let mut names: Vec<(&ast::Word, &str)> = Vec::new();
        names.extend(e.fields.iter().map(|f| (&f.key, "field")));
        names.extend(e.policies.iter().map(|p| (&p.name, "policy")));
        names.extend(e.specs.iter().map(|s| (&s.name, "spec")));
        names.extend(e.methods.iter().map(|m| (&m.name, "method")));
        if root && let Some(r) = e.repositories.first() {
            names.extend(r.ops.iter().map(|o| (&o.name, "op")));
        }
        names.extend(e.entities.iter().map(|c| (&c.name, "entity")));
        names.sort_by_key(|(w, _)| (w.pos.line, w.pos.col));
        for (w, kind) in names {
            if let Some(prev) = seen.get(&w.value) {
                self.err(codes::NAME_DUPLICATE, w.pos, format!("`{}` is already a {prev} in entity `{}`", w.value, e.name.value));
            } else {
                seen.insert(w.value.clone(), kind);
            }
        }
        let mut used = BTreeSet::new();
        for w in &e.uses {
            if !used.insert(w.value.clone()) {
                self.err(codes::NAME_DUPLICATE, w.pos, format!("`use {}` is written twice in entity `{}`", w.value, e.name.value));
            }
        }
        for f in &e.fields {
            self.field(f);
        }
        if let Some(r) = e.repositories.first().filter(|_| root) {
            self.repository(e, r);
        }
        for p in &e.policies {
            self.policy(p);
        }
        let ir = if root { self.m.entity(&e.name.value) } else { None };
        for s in &e.specs {
            self.spec(s, ir);
        }
        for m in &e.methods {
            self.activity(m, "method");
        }
        for c in &e.entities {
            self.entity(c, false);
        }
    }

    fn field(&mut self, f: &ast::Field) {
        let what = format!("field `{}`", f.key.value);
        if f.key.value == "id" {
            self.err(codes::RESERVED_KEY, f.key.pos, "`id` is reserved for the instance name: choose another field key");
        }
        if f.many > 1 {
            self.err(codes::SLOT_DUPLICATE, f.key.pos, format!("{what} has `many` more than once"));
        }
        if f.required > 1 {
            self.err(codes::SLOT_DUPLICATE, f.key.pos, format!("{what} has `required` more than once"));
        }
        self.texts(&f.descriptions, f.key.pos, "description", &what, false);
        match &f.ty {
            ast::TypeExpr::Group => {
                if f.fields.is_empty() {
                    self.err(codes::SLOT_MISSING, f.key.pos, format!("group {what} needs a block with one or more sub-fields"));
                }
                self.sub_fields(&f.fields, &f.key.value);
            }
            ast::TypeExpr::Choice => {
                if f.options.is_empty() {
                    self.err(codes::SLOT_MISSING, f.key.pos, format!("choice {what} needs a block with one or more options"));
                }
                let mut seen = BTreeSet::new();
                for o in &f.options {
                    if !seen.insert(o.key.value.clone()) {
                        self.err(codes::NAME_DUPLICATE, o.key.pos, format!("option `{}` is declared twice in {what}", o.key.value));
                    }
                    self.texts(&o.descriptions, o.key.pos, "description", &format!("option `{}`", o.key.value), false);
                    self.sub_fields(&o.fields, &o.key.value);
                }
            }
            ast::TypeExpr::Ref(targets) => {
                let mut seen = BTreeSet::new();
                for t in targets {
                    if !seen.insert(t.value.clone()) {
                        self.err(codes::NAME_DUPLICATE, t.pos, format!("`{}` is a ref candidate of `{}` twice", t.value, f.key.value));
                        continue;
                    }
                    self.ref_target(t);
                }
            }
            _ => {}
        }
    }

    fn sub_fields(&mut self, fields: &[ast::Field], owner: &str) {
        let mut seen = BTreeSet::new();
        for f in fields {
            if !seen.insert(f.key.value.clone()) {
                self.err(codes::NAME_DUPLICATE, f.key.pos, format!("field `{}` is declared twice in `{owner}`", f.key.value));
            }
            self.field(f);
        }
    }

    fn ref_target(&mut self, t: &ast::Word) {
        match t.value.split_once('.') {
            None => {
                if self.m.entity(&t.value).is_some() {
                    return;
                }
                let roots = self.m.roots_containing(&t.value);
                if let Some(r) = roots.first() {
                    let name = r.name.clone();
                    self.err(
                        codes::REF_TARGET_NOT_ROOT,
                        t.pos,
                        format!("`{}` is inside Aggregate {name}: ref points at root Entities only", t.value),
                    );
                } else {
                    self.err(codes::REF_TARGET_UNKNOWN, t.pos, format!("no root Entity `{}` in this model", t.value));
                }
            }
            Some((alias, name)) => {
                if !self.with_upstreams {
                    return; // another model's upstream: not followed (`spec/01` 6)
                }
                let Some(slot) = self.m.upstream(alias) else {
                    self.err(
                        codes::REF_TARGET_UNKNOWN,
                        t.pos,
                        format!("no upstream `{alias}`: register it with `upstream {alias} <location>`"),
                    );
                    return;
                };
                if self.m.use_of(alias, name).is_none() {
                    self.err(
                        codes::REF_TARGET_NOT_USED,
                        t.pos,
                        format!("`{}` is not used in this model: add \"use {}\" at the top level", t.value, t.value),
                    );
                    return;
                }
                if let Ok(up) = &slot.model
                    && up.entity(name).is_none()
                {
                    self.err(codes::REF_TARGET_UNKNOWN, t.pos, format!("upstream `{alias}` has no root Entity `{name}`"));
                }
            }
        }
    }

    fn repository(&mut self, e: &ast::EntityBlock, r: &ast::Repository) {
        let what = format!("`repository {}` of `{}`", r.medium.as_str(), e.name.value);
        let pos = r.medium_pos;
        self.count(&r.paths, |w| w.pos, pos, "path", &what, false);
        match r.medium {
            ast::Medium::Markdown => {
                self.count(&r.bodies, |b| b[0].pos, pos, "body", &what, true);
                if let Some(body) = r.bodies.first() {
                    let mut seen = BTreeSet::new();
                    for w in body {
                        if !seen.insert(w.value.clone()) {
                            self.err(codes::BODY_INVALID, w.pos, format!("`{}` is listed twice in body", w.value));
                            continue;
                        }
                        match e.fields.iter().find(|f| f.key.value == w.value) {
                            Some(f) if f.ty == ast::TypeExpr::Text && f.many == 0 => {}
                            Some(_) => self.err(
                                codes::BODY_INVALID,
                                w.pos,
                                format!("body field `{}` must be a single text field (not many)", w.value),
                            ),
                            None => self.err(
                                codes::BODY_INVALID,
                                w.pos,
                                format!("body names `{}`, which is not a root field of `{}`", w.value, e.name.value),
                            ),
                        }
                    }
                }
            }
            ast::Medium::External => {
                self.texts(&r.ids, pos, "id", &what, true);
                if !r.ops.iter().any(|o| o.name.value == "get") {
                    self.err(codes::SLOT_MISSING, pos, format!("{what} needs `op get`"));
                }
            }
            _ => {}
        }
        if let Some(p) = r.paths.first()
            && let Err(msg) = self.place_path(r.medium, &p.value)
        {
            self.err(codes::PATH_INVALID, p.pos, msg);
        }
        for op in &r.ops {
            self.activity(op, "op");
        }
    }

    fn place_path(&self, medium: ast::Medium, p: &str) -> Result<(), String> {
        let n = layout::normalize_rel(p)?;
        if in_adm(&n) {
            return Err("an instance place cannot be inside .adm/".into());
        }
        if medium == ast::Medium::Jsonl && !n.ends_with(".jsonl") {
            return Err("a jsonl path names a file ending in .jsonl".into());
        }
        Ok(())
    }

    /// Instance places of different Entities must not overlap or nest (case-insensitive).
    fn places(&mut self) {
        let mut claimed: Vec<(String, String, u32)> = Vec::new(); // lowercase area, entity, line
        for e in self.m.root_entities() {
            let Some(r) = &e.repository else { continue };
            let Some(place) = &r.resolved_path else { continue };
            if layout::normalize_rel(place).is_err() || in_adm(place) {
                continue;
            }
            let line = r.span.start_line;
            if r.medium == "jsonl" {
                claimed.push((place.to_lowercase(), e.name.clone(), line));
                claimed.push((layout::jsonl_attachment_base(place).to_lowercase(), e.name.clone(), line));
            } else {
                claimed.push((place.to_lowercase(), e.name.clone(), line));
            }
        }
        let nested = |a: &str, b: &str| a == b || b.starts_with(&format!("{a}/"));
        let mut reported = BTreeSet::new();
        for (i, (a, ea, _)) in claimed.iter().enumerate() {
            for (b, eb, lb) in claimed.iter().skip(i + 1) {
                let same_name = ea.eq_ignore_ascii_case(eb);
                if ea != eb && !same_name && (nested(a, b) || nested(b, a)) && reported.insert((ea.clone(), eb.clone())) {
                    self.line_err(
                        codes::PATH_OVERLAP,
                        *lb,
                        format!("instance places of `{ea}` and `{eb}` overlap: give each Entity its own place"),
                    );
                }
            }
        }
    }

    fn skill(&mut self, path: &ast::Word) {
        let p = &path.value;
        if let Err(msg) = layout::normalize_rel(p) {
            self.err(codes::SKILL_INVALID, path.pos, format!("skill path `{p}`: {msg}"));
            return;
        }
        match read_skill(&self.m.root, p) {
            Ok(info) => {
                let folder = layout::normalize_rel(p).unwrap_or_default();
                let folder = folder.rsplit('/').next().unwrap_or_default();
                if info.name != folder {
                    self.err(codes::SKILL_INVALID, path.pos, format!("SKILL.md name `{}` differs from its folder `{folder}`", info.name));
                }
            }
            Err(msg) => self.err(codes::SKILL_INVALID, path.pos, msg),
        }
    }

    fn run_cmd(&mut self, cmd: &ast::Word) {
        match crate::run::tokenize(&cmd.value) {
            Ok(tokens) => match crate::run::program_found(&tokens[0], &self.m.root, self.m.search_path.as_deref()) {
                Ok(true) => {}
                Ok(false) => self.err(codes::RUN_COMMAND_MISSING, cmd.pos, format!("command `{}` is not found", tokens[0])),
                Err(why) => self.err(codes::RUN_COMMAND_MISSING, cmd.pos, format!("command `{}` cannot be looked up: {why}", tokens[0])),
            },
            Err(msg) => self.err(codes::RUN_COMMAND_MISSING, cmd.pos, msg),
        }
    }

    /// Common body checks for `op`, `method` and `service` (`spec/01` 5.5, 8.5).
    fn activity(&mut self, a: &ast::Activity, kind: &str) {
        let what = format!("{kind} `{}`", a.name.value);
        self.count(&a.runs, |w| w.pos, a.name.pos, "run", &what, false);
        self.count(&a.skills, |w| w.pos, a.name.pos, "skill", &what, false);
        self.texts(&a.descriptions, a.name.pos, "description", &what, false);
        if a.runs.is_empty() && a.skills.is_empty() && a.descriptions.is_empty() {
            self.err(codes::SLOT_MISSING, a.name.pos, format!("{what} needs `description`, `run` or `skill`"));
            return;
        }
        if !a.skills.is_empty() {
            if let Some(r) = a.runs.first() {
                self.err(codes::SLOT_CONFLICT, r.pos, format!("{what} has `skill`: remove `run`"));
            }
            if let Some(d) = a.descriptions.first() {
                self.err(codes::SLOT_CONFLICT, d.pos, format!("{what} has `skill`: remove `description` (SKILL.md holds it)"));
            }
        }
        if let Some(p) = a.skills.first() {
            self.skill(p);
        }
        if let Some(cmd) = a.runs.first() {
            self.run_cmd(cmd);
        }
    }

    fn spec(&mut self, s: &ast::SpecBlock, entity: Option<&super::ir::Entity>) {
        let what = format!("spec `{}`", s.name.value);
        self.texts(&s.criteria, s.name.pos, "criteria", &what, true);
        self.count(&s.wheres, |w| Pos { line: w.lines.start, col: 1 }, s.name.pos, "where", &what, false);
        for w in &s.wheres {
            if w.conditions.is_empty() {
                self.line_err(codes::SLOT_MISSING, w.lines.start, format!("the where block of {what} needs one or more conditions"));
            }
            let Some(entity) = entity else { continue };
            for c in &w.conditions {
                if let Err(msg) = path::check_condition(entity, &c.path.value, c.op, c.value.as_deref()) {
                    self.err(codes::WHERE_INVALID, c.pos, msg);
                }
            }
        }
    }

    fn use_top(&mut self, u: &ast::UseTop) {
        let Some((alias, name)) = u.target.value.split_once('.') else {
            self.err(
                codes::USE_TARGET_UNKNOWN,
                u.target.pos,
                format!(
                    "top-level `use` takes an upstream element `<alias>.{}`; apply a Policy with `use` inside an Entity",
                    u.target.value
                ),
            );
            return;
        };
        if let Some(b) = &u.block {
            for p in &b.policies {
                self.policy(p);
            }
            for m in &b.methods {
                self.activity(m, "method");
            }
        }
        // What a use block holds is checked even when its upstream cannot be read (`D120`).
        let local_only = |c: &mut Self| {
            let Some(b) = &u.block else { return };
            let mut seen: BTreeSet<String> = BTreeSet::new();
            let mut names: Vec<&ast::Word> = Vec::new();
            names.extend(b.policies.iter().map(|p| &p.name));
            names.extend(b.specs.iter().map(|s| &s.name));
            names.extend(b.methods.iter().map(|m| &m.name));
            names.sort_by_key(|w| (w.pos.line, w.pos.col));
            for w in names {
                if !seen.insert(w.value.clone()) {
                    c.err(codes::NAME_DUPLICATE, w.pos, format!("`{}` is declared twice in this use block", w.value));
                }
            }
            for s in &b.specs {
                c.spec(s, None);
            }
        };
        if !self.with_upstreams {
            return;
        }
        let Some(slot) = self.m.upstream(alias) else {
            self.err(
                codes::USE_TARGET_UNKNOWN,
                u.target.pos,
                format!("no upstream `{alias}`: register it with `upstream {alias} <location>`"),
            );
            local_only(self);
            return;
        };
        let Ok(up) = &slot.model else {
            local_only(self);
            return;
        };
        if let Some(e) = up.entity(name) {
            let Some(b) = &u.block else { return };
            let mut seen: BTreeSet<String> = BTreeSet::new();
            let theirs: BTreeSet<&str> = e
                .policies
                .iter()
                .map(|p| p.name.as_str())
                .chain(e.specs.iter().map(|s| s.name.as_str()))
                .chain(e.methods.iter().map(|m| m.name.as_str()))
                .chain(e.repository.iter().flat_map(|r| r.ops.iter().map(|o| o.name.as_str())))
                .collect();
            let mut names: Vec<&ast::Word> = Vec::new();
            names.extend(b.policies.iter().map(|p| &p.name));
            names.extend(b.specs.iter().map(|s| &s.name));
            names.extend(b.methods.iter().map(|m| &m.name));
            names.sort_by_key(|w| (w.pos.line, w.pos.col));
            for w in names {
                if theirs.contains(w.value.as_str()) {
                    self.err(
                        codes::USE_BLOCK_INVALID,
                        w.pos,
                        format!("`{}` is already declared in upstream {}: a use block only adds", w.value, u.target.value),
                    );
                } else if !seen.insert(w.value.clone()) {
                    self.err(codes::NAME_DUPLICATE, w.pos, format!("`{}` is declared twice in this use block", w.value));
                }
            }
            for s in &b.specs {
                self.spec(s, Some(e));
            }
        } else if up.services().any(|s| s.name == name) {
            if u.block.is_some() {
                self.err(
                    codes::USE_BLOCK_INVALID,
                    u.target.pos,
                    format!("`use {}` names a Service: a Service takes no block", u.target.value),
                );
            }
        } else if !up.roots_containing(name).is_empty() {
            self.err(
                codes::USE_TARGET_UNKNOWN,
                u.target.pos,
                format!("`{name}` is inside an Aggregate of upstream `{alias}`: use its root"),
            );
        } else if up.shared_policies().any(|p| p.name == name) || up.ir.model.policies.iter().any(|p| p.name == name) {
            self.err(
                codes::USE_TARGET_UNKNOWN,
                u.target.pos,
                format!("`{}` is a Policy: apply it with `use {}` inside an Entity", u.target.value, u.target.value),
            );
        } else {
            self.err(codes::USE_TARGET_UNKNOWN, u.target.pos, format!("upstream `{alias}` has no Entity or Service `{name}`"));
        }
    }

    /// `use <Policy>` targets and unused top-level policies (`spec/01` 5.3).
    fn policy_uses(&mut self) {
        let mut used: BTreeSet<String> = BTreeSet::new();
        let mut uses: Vec<&ast::Word> = Vec::new();
        for item in &self.m.ast.items {
            match item {
                ast::TopItem::Entity(e) => uses.extend(e.uses.iter()),
                ast::TopItem::Use(u) => {
                    if let Some(b) = &u.block {
                        uses.extend(b.uses.iter());
                    }
                }
                _ => {}
            }
        }
        for w in uses {
            used.insert(w.value.clone());
            match w.value.split_once('.') {
                None => {
                    if self.m.shared_policies().any(|p| p.name == w.value) {
                        continue;
                    }
                    if self.m.ir.model.policies.iter().any(|p| p.name == w.value) {
                        self.err(
                            codes::POLICY_UNKNOWN,
                            w.pos,
                            format!(
                                "`{}` is a model-wide Policy and already applies everywhere: only top-level policies are used",
                                w.value
                            ),
                        );
                    } else {
                        self.err(codes::POLICY_UNKNOWN, w.pos, format!("no top-level policy `{}` in this model", w.value));
                    }
                }
                Some((alias, name)) => {
                    if !self.with_upstreams {
                        continue;
                    }
                    let Some(slot) = self.m.upstream(alias) else {
                        self.err(codes::POLICY_UNKNOWN, w.pos, format!("no upstream `{alias}`"));
                        continue;
                    };
                    if let Ok(up) = &slot.model
                        && !up.shared_policies().any(|p| p.name == name)
                    {
                        if up.ir.model.policies.iter().any(|p| p.name == name) {
                            self.err(
                                codes::POLICY_UNKNOWN,
                                w.pos,
                                format!("`{}` is a model-wide Policy of upstream `{alias}` and already applies here: only top-level policies are used", w.value),
                            );
                        } else {
                            self.err(codes::POLICY_UNKNOWN, w.pos, format!("upstream `{alias}` has no top-level policy `{name}`"));
                        }
                    }
                }
            }
        }
        for item in &self.m.ast.items {
            if let ast::TopItem::Policy(p) = item
                && !used.contains(&p.name.value)
            {
                let name = p.name.value.clone();
                self.err(
                    codes::POLICY_UNUSED,
                    p.name.pos,
                    format!("top-level policy `{name}` is not used by any Entity: add `use {name}` inside the Entities it applies to"),
                );
            }
        }
    }

    /// References between kinds must not form a cycle; self references are fine (`spec/01` 5.2).
    fn ref_cycles(&mut self) {
        let mut graph: BTreeMap<String, Vec<(String, Pos)>> = BTreeMap::new();
        fn collect(fields: &[ast::Field], out: &mut Vec<(String, Pos)>) {
            for f in fields {
                if let ast::TypeExpr::Ref(t) = &f.ty {
                    out.extend(t.iter().filter(|w| !w.value.contains('.')).map(|w| (w.value.clone(), w.pos)));
                }
                collect(&f.fields, out);
                for o in &f.options {
                    collect(&o.fields, out);
                }
            }
        }
        fn walk(e: &ast::EntityBlock, out: &mut Vec<(String, Pos)>) {
            collect(&e.fields, out);
            for c in &e.entities {
                walk(c, out);
            }
        }
        for item in &self.m.ast.items {
            if let ast::TopItem::Entity(e) = item {
                let mut edges = Vec::new();
                walk(e, &mut edges);
                edges.retain(|(t, _)| *t != e.name.value && self.m.entity(t).is_some());
                graph.insert(e.name.value.clone(), edges);
            }
        }
        // One report per group of Entities that reach each other (strongly connected component), in
        // O(V + E): a cycle through its first member, at the edge that closes it (`D120`).
        for group in strong_components(&graph) {
            if group.len() < 2 {
                continue;
            }
            let start = &group[0];
            let inside: BTreeSet<&String> = group.iter().collect();
            // Shortest path from `start` back to itself inside the group (breadth first).
            let mut parent: BTreeMap<&String, &String> = BTreeMap::new();
            let mut queue = std::collections::VecDeque::from([start]);
            let mut closing: Option<(&String, Pos)> = None;
            'search: while let Some(node) = queue.pop_front() {
                for (next, pos) in graph.get(node).into_iter().flatten() {
                    if next == start {
                        closing = Some((node, *pos));
                        break 'search;
                    }
                    if inside.contains(next) && !parent.contains_key(next) {
                        parent.insert(next, node);
                        queue.push_back(next);
                    }
                }
            }
            let Some((last, pos)) = closing else { continue };
            let mut path = vec![last.clone()];
            let mut cur = last;
            while cur != start {
                let Some(p) = parent.get(cur) else { break };
                cur = p;
                path.push(cur.clone());
            }
            path.reverse();
            path.push(start.clone());
            self.err(codes::REF_CYCLE, pos, format!("references form a cycle: {}", path.join(" → ")));
        }
    }
}

/// Strongly connected components (Tarjan, without recursion). Each component lists its members in name
/// order; components come in the order of their first member.
fn strong_components(graph: &BTreeMap<String, Vec<(String, Pos)>>) -> Vec<Vec<String>> {
    let names: Vec<&String> = graph.keys().collect();
    let index_of: BTreeMap<&String, usize> = names.iter().enumerate().map(|(i, n)| (*n, i)).collect();
    let succ: Vec<Vec<usize>> = names.iter().map(|n| graph[*n].iter().filter_map(|(t, _)| index_of.get(t).copied()).collect()).collect();
    let n = names.len();
    let (mut index, mut low, mut on_stack) = (vec![usize::MAX; n], vec![0; n], vec![false; n]);
    let (mut stack, mut out, mut next) = (Vec::new(), Vec::new(), 0);
    for root in 0..n {
        if index[root] != usize::MAX {
            continue;
        }
        let mut work: Vec<(usize, usize)> = vec![(root, 0)];
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root);
        on_stack[root] = true;
        while let Some(&mut (v, ref mut k)) = work.last_mut() {
            if let Some(&w) = succ[v].get(*k) {
                *k += 1;
                if index[w] == usize::MAX {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    work.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            work.pop();
            if let Some(&(parent, _)) = work.last() {
                low[parent] = low[parent].min(low[v]);
            }
            if low[v] == index[v] {
                let mut group = Vec::new();
                while let Some(w) = stack.pop() {
                    on_stack[w] = false;
                    group.push(names[w].clone());
                    if w == v {
                        break;
                    }
                }
                group.sort();
                out.push(group);
            }
        }
    }
    out.sort();
    out
}

/// Whether a model-relative path lies in `.adm/`: its first segment, ignoring case (`.Adm/x` is,
/// `.admin/x` is not; `spec/02` 1.2, `D118`).
fn in_adm(rel: &str) -> bool {
    rel.split('/').next().is_some_and(|first| first.eq_ignore_ascii_case(".adm"))
}
