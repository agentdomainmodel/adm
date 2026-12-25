//! `where` conditions and their one judgment function (`spec/04` 2.3), and `pattern` matching (2.4).
//!
//! `spec … where` and `adm search --where` share this code. The index only narrows candidates.

use crate::model::{
    ir,
    path::{QueryResolved, QueryStep},
};
use crate::syntax::ast::CmpOp;
use crate::value::canon::{CEnt, CField, CVal, InvalidSlot, invalid_affects_at};
use crate::value::scalar;
use serde_json::Value;
use std::cmp::Ordering;

/// One condition: `<path> <op> [<value>]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Cond {
    pub path: Vec<String>,
    pub op: CmpOp,
    pub value: Option<String>,
}

impl Cond {
    pub fn new(path: &str, op: CmpOp, value: Option<String>) -> Cond {
        Cond { path: path.split('.').map(str::to_string).collect(), op, value }
    }

    /// Parse `--where` text: `<path> <op> <value>` or `<path> exists|absent`.
    pub fn parse(s: &str) -> Result<Cond, String> {
        let c = crate::syntax::parse_condition(s, 1).map_err(|(_, m)| m)?;
        Ok(Cond::new(&c.path.value, c.op, c.value))
    }

    fn rest(&self) -> Cond {
        Cond { path: self.path[1..].to_vec(), op: self.op, value: self.value.clone() }
    }

    pub fn text(&self) -> String {
        match &self.value {
            Some(v) => format!("{} {} {v}", self.path.join("."), self.op.as_str()),
            None => format!("{} {}", self.path.join("."), self.op.as_str()),
        }
    }
}

/// The result of judging one instance.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Judgment {
    pub matched: bool,
    /// A queried path had an invalid written value that was omitted from canonical form: the instance does not match.
    pub invalid: bool,
    /// A date comparison could not be made (offset and local date-time): the instance does not match.
    pub incomparable: bool,
    /// The places of the elements that satisfied structured conditions (`Day/day-1`), one per group of
    /// conditions on the same structured path, in condition order.
    pub witness: Vec<String>,
}

struct Ctx<'a> {
    invalid: bool,
    incomparable: bool,
    slots: &'a [InvalidSlot],
}

impl<'a> Ctx<'a> {
    fn child(&self) -> Self {
        Ctx { invalid: false, incomparable: false, slots: self.slots }
    }
}

/// Judge an instance against conditions that all must hold (AND).
pub fn judge(decl: &ir::Entity, id: &str, e: &CEnt, conds: &[Cond]) -> Judgment {
    judge_with_invalid(decl, id, e, &[], conds)
}

/// Like [`judge`], accounting for declared slots whose written values were invalid and dropped.
pub fn judge_with_invalid(decl: &ir::Entity, id: &str, e: &CEnt, invalid_slots: &[InvalidSlot], conds: &[Cond]) -> Judgment {
    let mut ctx = Ctx { invalid: false, incomparable: false, slots: invalid_slots };
    let mut witness = Vec::new();
    let matched = eval_entity(&mut ctx, decl, id, e, conds, "", "", &mut witness);
    Judgment {
        matched,
        invalid: ctx.invalid && !matched,
        incomparable: ctx.incomparable && !matched,
        witness: if matched { witness } else { Vec::new() },
    }
}

fn join_dot(a: &str, b: &str) -> String {
    if a.is_empty() { b.to_string() } else { format!("{a}.{b}") }
}

fn group_by_head(conds: &[Cond]) -> Vec<(String, Vec<Cond>)> {
    let mut out: Vec<(String, Vec<Cond>)> = Vec::new();
    for c in conds {
        let head = c.path.first().cloned().unwrap_or_default();
        match out.iter_mut().find(|(h, _)| *h == head) {
            Some((_, v)) => v.push(c.clone()),
            None => out.push((head, vec![c.clone()])),
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn eval_entity(
    ctx: &mut Ctx,
    decl: &ir::Entity,
    id: &str,
    e: &CEnt,
    conds: &[Cond],
    kind_prefix: &str,
    place: &str,
    witness: &mut Vec<String>,
) -> bool {
    let mut any_invalid = false;
    let mut any_incomparable = false;
    for (head, group) in group_by_head(conds) {
        let mut sub = ctx.child();
        let ok = if head == "id" {
            let mut all_ok = true;
            for c in &group {
                if c.path.len() != 1 {
                    all_ok = false;
                    break;
                }
                let want = c.value.as_deref().unwrap_or_default();
                let m = match c.op {
                    CmpOp::Eq => id == want,
                    CmpOp::Ne => id != want,
                    _ => false,
                };
                if !m {
                    all_ok = false;
                    break;
                }
            }
            all_ok
        } else if let Some(kind) = decl.entities.iter().find(|c| c.name == head) {
            let child_kind_path = join_dot(kind_prefix, &head);
            eval_child_kind(
                &mut sub,
                kind,
                e.kind(&head).map(|k| k.items.as_slice()).unwrap_or_default(),
                &group,
                &child_kind_path,
                place,
                witness,
            )
        } else if let Some(f) = decl.fields.iter().find(|f| f.key == head) {
            let field_path = join_dot(kind_prefix, &head);
            eval_field(&mut sub, f, e.field(&head).map(|c| &c.val), &group, &field_path, place, witness)
        } else {
            false // not declared here: never matches (`spec/04` 2.4)
        };
        if !ok {
            if !sub.invalid && !sub.incomparable {
                return false; // definitively false: overrides any uncertain sibling
            }
            any_invalid |= sub.invalid;
            any_incomparable |= sub.incomparable;
        }
    }
    if any_invalid || any_incomparable {
        ctx.invalid |= any_invalid;
        ctx.incomparable |= any_incomparable;
        return false;
    }
    true
}

fn eval_child_kind(
    ctx: &mut Ctx,
    kind: &ir::Entity,
    items: &[crate::value::canon::CChild],
    group: &[Cond],
    child_kind_path: &str,
    place: &str,
    witness: &mut Vec<String>,
) -> bool {
    let kind_invalid = invalid_affects_at(ctx.slots, place, child_kind_path);
    let (here, inner): (Vec<&Cond>, Vec<&Cond>) = group.iter().partition(|c| c.path.len() == 1);
    let mut any_invalid = false;
    for c in &here {
        match c.op {
            CmpOp::Exists => {
                if items.is_empty() {
                    if kind_invalid {
                        any_invalid = true;
                    } else {
                        return false;
                    }
                }
            }
            CmpOp::Absent => {
                if !items.is_empty() {
                    return false;
                }
                if kind_invalid {
                    any_invalid = true;
                }
            }
            _ => return false,
        }
    }
    if inner.is_empty() {
        if any_invalid {
            ctx.invalid = true;
            return false;
        }
        return true;
    }
    let rest: Vec<Cond> = inner.iter().map(|c| c.rest()).collect();
    let mut found = false;
    let mut inner_invalid = false;
    let mut inner_incomparable = false;
    for it in items {
        let p = join(place, &format!("{}/{}", kind.name, it.id));
        let mut w = Vec::new();
        let mut sub = ctx.child();
        if eval_entity(&mut sub, kind, &it.id, &it.ent, &rest, child_kind_path, &p, &mut w) {
            found = true;
            if w.is_empty() {
                witness.push(p);
            } else {
                witness.extend(w);
            }
            break;
        }
        inner_invalid |= sub.invalid;
        inner_incomparable |= sub.incomparable;
    }
    if !found {
        if inner_invalid || kind_invalid || any_invalid {
            ctx.invalid = true;
        }
        if inner_incomparable {
            ctx.incomparable = true;
        }
        return false;
    }
    if any_invalid {
        ctx.invalid = true;
        return false;
    }
    true
}

fn join(a: &str, b: &str) -> String {
    if a.is_empty() { b.to_string() } else { format!("{a}/{b}") }
}

fn eval_fields(
    ctx: &mut Ctx,
    decls: &[ir::Field],
    vals: &[CField],
    conds: &[Cond],
    kind_prefix: &str,
    place: &str,
    witness: &mut Vec<String>,
) -> bool {
    let mut any_invalid = false;
    let mut any_incomparable = false;
    for (head, group) in group_by_head(conds) {
        let Some(f) = decls.iter().find(|f| f.key == head) else { return false };
        let v = vals.iter().find(|c| c.key == head).map(|c| &c.val);
        let field_path = join_dot(kind_prefix, &head);
        let mut sub = ctx.child();
        if !eval_field(&mut sub, f, v, &group, &field_path, place, witness) {
            if !sub.invalid && !sub.incomparable {
                return false;
            }
            any_invalid |= sub.invalid;
            any_incomparable |= sub.incomparable;
        }
    }
    if any_invalid || any_incomparable {
        ctx.invalid |= any_invalid;
        ctx.incomparable |= any_incomparable;
        return false;
    }
    true
}

/// Conditions whose path starts at field `f` (with value `v`, `None` when absent).
fn eval_field(
    ctx: &mut Ctx,
    f: &ir::Field,
    v: Option<&CVal>,
    conds: &[Cond],
    field_path: &str,
    place: &str,
    witness: &mut Vec<String>,
) -> bool {
    let slot_invalid = invalid_affects_at(ctx.slots, place, field_path);
    let structured = f.kind == "group" || (f.kind == "choice" && f.options.iter().any(|o| !o.fields.is_empty()));
    if f.many {
        let items: Vec<&CVal> = match v {
            Some(CVal::List(items)) => items.iter().map(|i| &i.val).collect(),
            _ => vec![],
        };
        let (here, inner): (Vec<&Cond>, Vec<&Cond>) = conds.iter().partition(|c| c.path.len() == 1);
        // Presence of the whole list, and `!=` meaning "not in the list".
        let mut per_element: Vec<Cond> = inner.iter().map(|c| (*c).clone()).collect();
        let mut ranges: Vec<&Cond> = Vec::new();
        let mut any_invalid = false;
        let mut any_incomparable = false;
        for c in here {
            match c.op {
                CmpOp::Exists => {
                    if items.is_empty() {
                        if slot_invalid {
                            any_invalid = true;
                        } else {
                            return false;
                        }
                    }
                }
                CmpOp::Absent => {
                    if !items.is_empty() {
                        return false;
                    }
                    if slot_invalid {
                        any_invalid = true;
                    }
                }
                CmpOp::Ne => {
                    let val = c.value.as_deref().unwrap_or_default();
                    let mut saw_incomparable = false;
                    for it in &items {
                        let mut local = ctx.child();
                        if scalar_eq(&mut local, f, it, val) {
                            return false; // definitely present: `!=` is definitively false
                        }
                        if local.incomparable {
                            saw_incomparable = true;
                        }
                    }
                    if slot_invalid {
                        any_invalid = true;
                    } else if saw_incomparable {
                        any_incomparable = true;
                    }
                }
                CmpOp::Eq if !structured => {
                    let val = c.value.as_deref().unwrap_or_default();
                    let mut matched_one = false;
                    let mut saw_incomparable = false;
                    for it in &items {
                        let mut local = ctx.child();
                        if scalar_eq(&mut local, f, it, val) {
                            matched_one = true;
                            break;
                        }
                        saw_incomparable |= local.incomparable;
                    }
                    if !matched_one {
                        if slot_invalid {
                            any_invalid = true;
                        } else if saw_incomparable {
                            any_incomparable = true;
                        } else {
                            return false;
                        }
                    }
                }
                CmpOp::Eq => per_element.push(c.clone()),
                _ => ranges.push(c),
            }
        }
        if !ranges.is_empty() {
            let mut matched_one = false;
            let mut saw_incomparable = false;
            for it in &items {
                let mut item_ok = true;
                let mut item_incomparable = false;
                for c in &ranges {
                    let mut local = ctx.child();
                    if !compare(&mut local, f, Some(it), c, false) {
                        item_ok = false;
                        if local.incomparable {
                            item_incomparable = true;
                        } else {
                            item_incomparable = false;
                            break;
                        }
                    }
                }
                if item_ok {
                    matched_one = true;
                    break;
                }
                if item_incomparable {
                    saw_incomparable = true;
                }
            }
            if !matched_one {
                if slot_invalid {
                    any_invalid = true;
                } else if saw_incomparable {
                    any_incomparable = true;
                } else {
                    return false;
                }
            }
        }
        if !per_element.is_empty() {
            let mut matched_elem = false;
            let mut elem_invalid = false;
            let mut elem_incomparable = false;
            for (i, it) in items.iter().enumerate() {
                let p = join(place, &format!("{}[{i}]", f.key));
                let mut w = Vec::new();
                let mut sub = ctx.child();
                if eval_element(&mut sub, f, it, &per_element, field_path, &p, &mut w) {
                    if w.is_empty() {
                        witness.push(p);
                    } else {
                        witness.extend(w);
                    }
                    matched_elem = true;
                    break;
                }
                elem_invalid |= sub.invalid;
                elem_incomparable |= sub.incomparable;
            }
            if !matched_elem {
                if elem_invalid || slot_invalid {
                    any_invalid = true;
                } else if elem_incomparable {
                    any_incomparable = true;
                } else {
                    return false;
                }
            }
        }
        if any_invalid || any_incomparable {
            ctx.invalid |= any_invalid;
            ctx.incomparable |= any_incomparable;
            return false;
        }
        return true;
    }
    let (here, inner): (Vec<&Cond>, Vec<&Cond>) = conds.iter().partition(|c| c.path.len() == 1);
    let mut any_invalid = false;
    let mut any_incomparable = false;
    for c in here {
        let mut sub = ctx.child();
        if !compare(&mut sub, f, v, c, slot_invalid) {
            if !sub.invalid && !sub.incomparable {
                return false;
            }
            any_invalid |= sub.invalid;
            any_incomparable |= sub.incomparable;
        }
    }
    if !inner.is_empty() {
        let rest: Vec<Cond> = inner.iter().map(|c| c.rest()).collect();
        let mut sub = ctx.child();
        let ok = match f.kind.as_str() {
            "group" => match v {
                Some(CVal::Group(fields)) => eval_fields(&mut sub, &f.fields, fields, &rest, field_path, place, witness),
                // Container-existence premise (`0.2.0`): an absent group never matches sub-field conditions.
                _ => {
                    if slot_invalid {
                        sub.invalid = true;
                    }
                    false
                }
            },
            "choice" => eval_option_paths(&mut sub, f, v, &rest, field_path, place, slot_invalid, witness),
            _ => false,
        };
        if !ok {
            if !sub.invalid && !sub.incomparable {
                return false;
            }
            any_invalid |= sub.invalid;
            any_incomparable |= sub.incomparable;
        }
    }
    if any_invalid || any_incomparable {
        ctx.invalid |= any_invalid;
        ctx.incomparable |= any_incomparable;
        return false;
    }
    true
}

/// Conditions inside one element of a structured `many` field.
fn eval_element(ctx: &mut Ctx, f: &ir::Field, v: &CVal, conds: &[Cond], field_path: &str, place: &str, witness: &mut Vec<String>) -> bool {
    let (here, inner): (Vec<&Cond>, Vec<&Cond>) = conds.iter().partition(|c| c.path.len() == 1);
    let mut any_invalid = false;
    let mut any_incomparable = false;
    for c in here {
        let mut sub = ctx.child();
        if !compare(&mut sub, f, Some(v), c, false) {
            if !sub.invalid && !sub.incomparable {
                return false;
            }
            any_invalid |= sub.invalid;
            any_incomparable |= sub.incomparable;
        }
    }
    let rest: Vec<Cond> = inner.iter().map(|c| c.rest()).collect();
    if !rest.is_empty() {
        let mut sub = ctx.child();
        let ok = match v {
            CVal::Group(fields) => eval_fields(&mut sub, &f.fields, fields, &rest, field_path, place, witness),
            CVal::Choice { .. } => eval_option_paths(&mut sub, f, Some(v), &rest, field_path, place, false, witness),
            _ => false,
        };
        if !ok {
            if !sub.invalid && !sub.incomparable {
                return false;
            }
            any_invalid |= sub.invalid;
            any_incomparable |= sub.incomparable;
        }
    }
    if any_invalid || any_incomparable {
        ctx.invalid |= any_invalid;
        ctx.incomparable |= any_incomparable;
        return false;
    }
    true
}

/// `payment.card.last4 = 0482`: paths through an option's sub-fields.
/// Container-existence premise (`0.2.0`): an absent choice or a different chosen branch never matches.
#[allow(clippy::too_many_arguments)]
fn eval_option_paths(
    ctx: &mut Ctx,
    f: &ir::Field,
    v: Option<&CVal>,
    conds: &[Cond],
    field_path: &str,
    place: &str,
    slot_invalid: bool,
    witness: &mut Vec<String>,
) -> bool {
    let Some(CVal::Choice { option, fields }) = v else {
        if slot_invalid {
            ctx.invalid = true;
        }
        return false;
    };
    let mut any_invalid = false;
    let mut any_incomparable = false;
    for (opt_key, group) in group_by_head(conds) {
        let Some(opt) = f.options.iter().find(|o| o.key == opt_key) else { return false };
        if *option != opt_key {
            return false;
        }
        let rest: Vec<Cond> = group.iter().map(Cond::rest).collect();
        let opt_path = format!("{field_path}.{opt_key}");
        let mut sub = ctx.child();
        if !eval_fields(&mut sub, &opt.fields, fields, &rest, &opt_path, place, witness) {
            if !sub.invalid && !sub.incomparable {
                return false;
            }
            any_invalid |= sub.invalid;
            any_incomparable |= sub.incomparable;
        }
    }
    if any_invalid || any_incomparable {
        ctx.invalid |= any_invalid;
        ctx.incomparable |= any_incomparable;
        return false;
    }
    true
}

fn scalar_eq(ctx: &mut Ctx, f: &ir::Field, v: &CVal, want: &str) -> bool {
    compare(ctx, f, Some(v), &Cond { path: vec![], op: CmpOp::Eq, value: Some(want.to_string()) }, false)
}

/// One comparison on a scalar (or the chosen option of a choice).
fn compare(ctx: &mut Ctx, f: &ir::Field, v: Option<&CVal>, c: &Cond, slot_invalid: bool) -> bool {
    if v.is_none() && slot_invalid {
        ctx.invalid = true;
        return false;
    }
    let present = v.is_some();
    match c.op {
        CmpOp::Exists => return present,
        CmpOp::Absent => return !present,
        _ => {}
    }
    let want = c.value.as_deref().unwrap_or_default();
    let Some(v) = v else {
        return c.op == CmpOp::Ne; // `!=` holds when the field is empty
    };
    let ord: Option<Ordering> = match (f.kind.as_str(), v) {
        ("number", CVal::Number(n)) => scalar::parse_number(want).and_then(|w| n.partial_cmp(&w)),
        ("date", CVal::Date(d)) => match (scalar::parse_date(d), scalar::parse_date(want)) {
            (Some(a), Some(b)) => {
                let o = scalar::compare_dates(&a, &b);
                if o.is_none() {
                    ctx.incomparable = true;
                }
                o
            }
            _ => None,
        },
        (_, CVal::Choice { option, .. }) => matches!(c.op, CmpOp::Eq | CmpOp::Ne).then(|| option.as_str().cmp(want)),
        (_, other) => {
            let text = other.scalar_text().unwrap_or_default();
            if matches!(c.op, CmpOp::Eq | CmpOp::Ne) { Some(text.as_str().cmp(want)) } else { None }
        }
    };
    let Some(o) = ord else {
        return false;
    };
    let matched = match c.op {
        CmpOp::Eq => o == Ordering::Equal,
        CmpOp::Ne => o != Ordering::Equal,
        CmpOp::Gt => o == Ordering::Greater,
        CmpOp::Ge => o != Ordering::Less,
        CmpOp::Lt => o == Ordering::Less,
        CmpOp::Le => o != Ordering::Greater,
        CmpOp::Exists | CmpOp::Absent => false,
    };
    if slot_invalid && ((c.op == CmpOp::Ne && matched) || (c.op != CmpOp::Ne && !matched)) {
        ctx.invalid = true;
        return false;
    }
    matched
}

/// The value at a kind path in an instance, for evidence lines: `(place, text)` pairs in written order.
/// Whether one place (`Day/day-1`) lies inside or around another, by whole path segments.
pub fn same_branch(a: &str, b: &str) -> bool {
    let (sa, sb): (Vec<&str>, Vec<&str>) = (a.split('/').collect(), b.split('/').collect());
    let n = sa.len().min(sb.len());
    sa[..n] == sb[..n]
}

pub fn values_at(e: &CEnt, path: &str) -> Vec<(String, String)> {
    crate::value::canon::leaves(e).into_iter().filter(|l| l.field_path == path).map(|l| (l.child_path, l.text)).collect()
}

/// Like [`values_at`], but also handles `id` and `<Child>.id` for `--where` evidence.
pub fn values_at_with_id(decl: &ir::Entity, id: &str, e: &CEnt, path: &str) -> Vec<(String, String)> {
    if matches!(crate::model::path::resolve_query(decl, path).map(|r| r.target), Ok(crate::model::path::QueryTarget::Id)) {
        if path == "id" {
            return vec![(String::new(), id.to_string())];
        }
        if let Some(prefix) = path.strip_suffix(".id") {
            let kinds: Vec<&str> = prefix.split('.').collect();
            let mut out = Vec::new();
            collect_child_ids(e, &kinds, "", &mut out);
            return out;
        }
    }
    values_at(e, path)
}

fn collect_child_ids(e: &CEnt, kinds: &[&str], place: &str, out: &mut Vec<(String, String)>) {
    let Some((&head, rest)) = kinds.split_first() else { return };
    let Some(kind) = e.kind(head) else { return };
    for item in &kind.items {
        let p = join(place, &format!("{head}/{}", item.id));
        if rest.is_empty() {
            out.push((p, item.id.clone()));
        } else {
            collect_child_ids(&item.ent, rest, &p, out);
        }
    }
}

/// Project a resolved scalar (or `id`) path across an entire instance for `--show`.
/// Preserves native JSON types; paths crossing a child Entity or `many` field return an array (or `null` when empty).
pub fn project(id: &str, e: &CEnt, resolved: &QueryResolved) -> Value {
    let mut collected = Vec::new();
    project_entity(id, e, &resolved.steps, &mut collected);
    if resolved.is_many() {
        if collected.is_empty() { Value::Null } else { Value::Array(collected) }
    } else {
        collected.into_iter().next().unwrap_or(Value::Null)
    }
}

fn project_entity(id: &str, e: &CEnt, steps: &[QueryStep], out: &mut Vec<Value>) {
    let Some((step, rest)) = steps.split_first() else { return };
    match step {
        QueryStep::Id => {
            if rest.is_empty() {
                out.push(Value::String(id.to_string()));
            }
        }
        QueryStep::Entity(child_decl) => {
            let Some(kind) = e.kind(&child_decl.name) else { return };
            for item in &kind.items {
                project_entity(&item.id, &item.ent, rest, out);
            }
        }
        QueryStep::Field(f) => {
            if let Some(cf) = e.field(&f.key) {
                project_val(&cf.val, rest, out);
            }
        }
        QueryStep::Option(_) => {}
    }
}

fn project_fields(fields: &[CField], steps: &[QueryStep], out: &mut Vec<Value>) {
    let Some((QueryStep::Field(f), rest)) = steps.split_first() else { return };
    if let Some(cf) = fields.iter().find(|cf| cf.key == f.key) {
        project_val(&cf.val, rest, out);
    }
}

fn project_val(v: &CVal, rest: &[QueryStep], out: &mut Vec<Value>) {
    if let CVal::List(items) = v {
        for it in items {
            project_val(&it.val, rest, out);
        }
        return;
    }
    if rest.is_empty() {
        match v {
            CVal::Text(s) | CVal::Date(s) | CVal::Ref(s) => out.push(Value::String(s.clone())),
            CVal::Number(n) => out.push(scalar::number_json(*n)),
            CVal::Choice { option, .. } => out.push(Value::String(option.clone())),
            CVal::Group(_) | CVal::List(_) => {}
        }
        return;
    }
    match v {
        CVal::Group(fields) => project_fields(fields, rest, out),
        CVal::Choice { option, fields } => {
            if let Some((QueryStep::Option(opt), after_opt)) = rest.split_first()
                && *option == opt.key
            {
                project_fields(fields, after_opt, out);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
