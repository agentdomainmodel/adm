//! `where` conditions and their one judgment function (`spec/04` 2.3), and `pattern` matching (2.4).
//!
//! `spec … where` and `adm search --where` share this code. The index only narrows candidates.

use crate::model::ir;
use crate::syntax::ast::CmpOp;
use crate::value::canon::{CEnt, CField, CVal};
use crate::value::scalar;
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
    /// A date comparison could not be made (offset and local date-time): the instance does not match.
    pub incomparable: bool,
    /// The places of the elements that satisfied structured conditions (`Day/day-1`), one per group of
    /// conditions on the same structured path, in condition order.
    pub witness: Vec<String>,
}

struct Ctx {
    incomparable: bool,
}

/// Judge an instance against conditions that all must hold (AND).
pub fn judge(decl: &ir::Entity, e: &CEnt, conds: &[Cond]) -> Judgment {
    let mut ctx = Ctx { incomparable: false };
    let mut witness = Vec::new();
    let matched = eval_entity(&mut ctx, decl, e, conds, "", &mut witness);
    Judgment { matched, incomparable: ctx.incomparable && !matched, witness: if matched { witness } else { Vec::new() } }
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

fn eval_entity(ctx: &mut Ctx, decl: &ir::Entity, e: &CEnt, conds: &[Cond], place: &str, witness: &mut Vec<String>) -> bool {
    for (head, group) in group_by_head(conds) {
        if let Some(kind) = decl.entities.iter().find(|c| c.name == head) {
            let items = e.kind(&head).map(|k| k.items.as_slice()).unwrap_or_default();
            let (here, inner): (Vec<Cond>, Vec<Cond>) = group.into_iter().partition(|c| c.path.len() == 1);
            for c in &here {
                let ok = match c.op {
                    CmpOp::Exists => !items.is_empty(),
                    CmpOp::Absent => items.is_empty(),
                    _ => false,
                };
                if !ok {
                    return false;
                }
            }
            if inner.is_empty() {
                continue;
            }
            let rest: Vec<Cond> = inner.iter().map(Cond::rest).collect();
            let mut found = false;
            for it in items {
                let p = join(place, &format!("{head}/{}", it.id));
                let mut w = Vec::new();
                if eval_entity(ctx, kind, &it.ent, &rest, &p, &mut w) {
                    found = true;
                    if w.is_empty() {
                        witness.push(p);
                    } else {
                        witness.extend(w);
                    }
                    break;
                }
            }
            if !found {
                return false;
            }
        } else if let Some(f) = decl.fields.iter().find(|f| f.key == head) {
            if !eval_field(ctx, f, e.field(&head).map(|c| &c.val), &group, place, witness) {
                return false;
            }
        } else {
            return false; // not declared here: never matches (`spec/04` 2.4)
        }
    }
    true
}

fn join(a: &str, b: &str) -> String {
    if a.is_empty() { b.to_string() } else { format!("{a}/{b}") }
}

fn eval_fields(ctx: &mut Ctx, decls: &[ir::Field], vals: &[CField], conds: &[Cond], place: &str, witness: &mut Vec<String>) -> bool {
    for (head, group) in group_by_head(conds) {
        let Some(f) = decls.iter().find(|f| f.key == head) else { return false };
        let v = vals.iter().find(|c| c.key == head).map(|c| &c.val);
        if !eval_field(ctx, f, v, &group, place, witness) {
            return false;
        }
    }
    true
}

/// Conditions whose path starts at field `f` (with value `v`, `None` when absent).
fn eval_field(ctx: &mut Ctx, f: &ir::Field, v: Option<&CVal>, conds: &[Cond], place: &str, witness: &mut Vec<String>) -> bool {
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
        for c in here {
            match c.op {
                CmpOp::Exists if items.is_empty() => return false,
                CmpOp::Absent if !items.is_empty() => return false,
                CmpOp::Exists | CmpOp::Absent => {}
                CmpOp::Ne => {
                    let val = c.value.as_deref().unwrap_or_default();
                    if items.iter().any(|it| scalar_eq(ctx, f, it, val)) {
                        return false;
                    }
                }
                CmpOp::Eq if !structured => {
                    let val = c.value.as_deref().unwrap_or_default();
                    if !items.iter().any(|it| scalar_eq(ctx, f, it, val)) {
                        return false;
                    }
                }
                CmpOp::Eq => per_element.push(c.clone()),
                _ => ranges.push(c),
            }
        }
        if !ranges.is_empty() && !items.iter().any(|it| ranges.iter().all(|c| compare(ctx, f, Some(it), c))) {
            return false;
        }
        if per_element.is_empty() {
            return true;
        }
        for (i, it) in items.iter().enumerate() {
            let p = join(place, &format!("{}[{i}]", f.key));
            let mut w = Vec::new();
            if eval_element(ctx, f, it, &per_element, &p, &mut w) {
                if w.is_empty() {
                    witness.push(p);
                } else {
                    witness.extend(w);
                }
                return true;
            }
        }
        return false;
    }
    let (here, inner): (Vec<&Cond>, Vec<&Cond>) = conds.iter().partition(|c| c.path.len() == 1);
    for c in here {
        if !compare(ctx, f, v, c) {
            return false;
        }
    }
    if inner.is_empty() {
        return true;
    }
    let rest: Vec<Cond> = inner.iter().map(|c| c.rest()).collect();
    match f.kind.as_str() {
        "group" => {
            let vals: &[CField] = match v {
                Some(CVal::Group(fields)) => fields,
                _ => &[],
            };
            eval_fields(ctx, &f.fields, vals, &rest, place, witness)
        }
        "choice" => eval_option_paths(ctx, f, v, &rest, place, witness),
        _ => false,
    }
}

/// Conditions inside one element of a structured `many` field.
fn eval_element(ctx: &mut Ctx, f: &ir::Field, v: &CVal, conds: &[Cond], place: &str, witness: &mut Vec<String>) -> bool {
    let (here, inner): (Vec<&Cond>, Vec<&Cond>) = conds.iter().partition(|c| c.path.len() == 1);
    for c in here {
        if !compare(ctx, f, Some(v), c) {
            return false;
        }
    }
    let rest: Vec<Cond> = inner.iter().map(|c| c.rest()).collect();
    if rest.is_empty() {
        return true;
    }
    match v {
        CVal::Group(fields) => eval_fields(ctx, &f.fields, fields, &rest, place, witness),
        CVal::Choice { .. } => eval_option_paths(ctx, f, Some(v), &rest, place, witness),
        _ => false,
    }
}

/// `payment.card.last4 = 0482`: paths through an option's sub-fields.
fn eval_option_paths(ctx: &mut Ctx, f: &ir::Field, v: Option<&CVal>, conds: &[Cond], place: &str, witness: &mut Vec<String>) -> bool {
    for (opt_key, group) in group_by_head(conds) {
        let Some(opt) = f.options.iter().find(|o| o.key == opt_key) else { return false };
        let vals: &[CField] = match v {
            Some(CVal::Choice { option, fields }) if *option == opt_key => fields,
            _ => &[],
        };
        let rest: Vec<Cond> = group.iter().map(Cond::rest).collect();
        if !eval_fields(ctx, &opt.fields, vals, &rest, place, witness) {
            return false;
        }
    }
    true
}

fn scalar_eq(ctx: &mut Ctx, f: &ir::Field, v: &CVal, want: &str) -> bool {
    compare(ctx, f, Some(v), &Cond { path: vec![], op: CmpOp::Eq, value: Some(want.to_string()) })
}

/// One comparison on a scalar (or the chosen option of a choice).
fn compare(ctx: &mut Ctx, f: &ir::Field, v: Option<&CVal>, c: &Cond) -> bool {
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
    match c.op {
        CmpOp::Eq => o == Ordering::Equal,
        CmpOp::Ne => o != Ordering::Equal,
        CmpOp::Gt => o == Ordering::Greater,
        CmpOp::Ge => o != Ordering::Less,
        CmpOp::Lt => o == Ordering::Less,
        CmpOp::Le => o != Ordering::Greater,
        CmpOp::Exists | CmpOp::Absent => false,
    }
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

#[cfg(test)]
mod tests;
