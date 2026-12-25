//! Canonical form (`spec/02` 4.1): the raw tree read through the declaration.
//!
//! This is the one place where empty values are normalized and types are applied
//! (`spec/02` 3.1·3.3, layer 3 of `spec/03` 4.1). Every medium goes through it.

use super::raw::{At, Raw};
use super::scalar;
use crate::diag::{Diagnostic, codes};
use crate::layout::{self, Address};
use crate::model::ir;
use serde_json::{Map, Value};

/// A typed value.
#[derive(Debug, Clone, PartialEq)]
pub enum CVal {
    Text(String),
    Number(f64),
    Date(String),
    Ref(String),
    Choice { option: String, fields: Vec<CField> },
    Group(Vec<CField>),
    List(Vec<Item>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub at: At,
    pub val: CVal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CField {
    pub key: String,
    pub at: At,
    pub val: CVal,
}

/// An Entity instance (root or inside the boundary): its fields and its child Entities.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CEnt {
    pub fields: Vec<CField>,
    pub kinds: Vec<CKind>,
}

/// The instances of one child Entity kind inside a parent.
#[derive(Debug, Clone, PartialEq)]
pub struct CKind {
    pub name: String,
    pub at: At,
    pub items: Vec<CChild>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CChild {
    pub id: String,
    pub at: At,
    pub ent: CEnt,
}

impl CEnt {
    pub fn field(&self, key: &str) -> Option<&CField> {
        self.fields.iter().find(|f| f.key == key)
    }

    pub fn kind(&self, name: &str) -> Option<&CKind> {
        self.kinds.iter().find(|k| k.name == name)
    }

    /// Deepest boundary level below this one (0 when there are no children).
    pub fn depth(&self) -> u32 {
        self.kinds.iter().flat_map(|k| &k.items).map(|c| 1 + c.ent.depth()).max().unwrap_or(0)
    }

    /// The child at `Day/day-1/Stop/namba`.
    pub fn child(&self, loc: &str) -> Option<&CEnt> {
        let parts: Vec<&str> = loc.split('/').collect();
        if !parts.len().is_multiple_of(2) {
            return None;
        }
        let mut cur = self;
        for pair in parts.chunks(2) {
            cur = &cur.kind(pair[0])?.items.iter().find(|c| c.id == pair[1])?.ent;
        }
        Some(cur)
    }

    /// Canonical JSON (fields as written, then child Entities keyed by name).
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        for f in &self.fields {
            m.insert(f.key.clone(), f.val.to_json());
        }
        for k in &self.kinds {
            let mut items = Map::new();
            for c in &k.items {
                items.insert(c.id.clone(), c.ent.to_json());
            }
            m.insert(k.name.clone(), Value::Object(items));
        }
        Value::Object(m)
    }
}

impl CVal {
    pub fn to_json(&self) -> Value {
        match self {
            CVal::Text(s) | CVal::Date(s) | CVal::Ref(s) => Value::String(s.clone()),
            CVal::Number(n) => scalar::number_json(*n),
            CVal::Choice { option, fields } if fields.is_empty() => Value::String(option.clone()),
            CVal::Choice { option, fields } => {
                let mut inner = Map::new();
                for f in fields {
                    inner.insert(f.key.clone(), f.val.to_json());
                }
                let mut m = Map::new();
                m.insert(option.clone(), Value::Object(inner));
                Value::Object(m)
            }
            CVal::Group(fields) => {
                let mut m = Map::new();
                for f in fields {
                    m.insert(f.key.clone(), f.val.to_json());
                }
                Value::Object(m)
            }
            CVal::List(items) => Value::Array(items.iter().map(|i| i.val.to_json()).collect()),
        }
    }

    /// The text of a scalar value as the index and `pattern` see it.
    pub fn scalar_text(&self) -> Option<String> {
        match self {
            CVal::Text(s) | CVal::Date(s) | CVal::Ref(s) => Some(s.clone()),
            CVal::Number(n) => Some(scalar::number_json(*n).to_string()),
            CVal::Choice { option, .. } => Some(option.clone()),
            _ => None,
        }
    }
}

/// Reads raw trees through declarations and collects layer-3 problems.
pub struct Interp<'a> {
    pub file: &'a str,
    pub diags: Vec<Diagnostic>,
}

fn blank(r: &Raw) -> bool {
    match r {
        Raw::Null(_) => true,
        Raw::Str { text, .. } => text.trim().is_empty(),
        _ => false,
    }
}

impl<'a> Interp<'a> {
    pub fn new(file: &'a str) -> Self {
        Interp { file, diags: Vec::new() }
    }

    fn err(&mut self, code: &str, at: At, msg: impl Into<String>) {
        self.diags.push(Diagnostic::error(code, self.file, at.line, Some(at.col), msg));
    }

    /// Read an instance map through an Entity declaration. `at` locates the instance for missing fields.
    pub fn entity(&mut self, decl: &ir::Entity, raw: &Raw, at: At) -> CEnt {
        match raw {
            Raw::Null(_) => self.entries(decl, &[], at),
            Raw::Map { entries, .. } => self.entries(decl, entries, at),
            other => {
                self.err(
                    codes::TYPE_MISMATCH,
                    other.at(),
                    format!("an instance of {} is a map of fields, not {}", decl.name, other.describe()),
                );
                CEnt::default()
            }
        }
    }

    fn entries(&mut self, decl: &ir::Entity, entries: &[(String, At, Raw)], at: At) -> CEnt {
        let mut out = CEnt::default();
        let mut written = Vec::new();
        for (k, kat, v) in entries {
            if let Some(f) = decl.fields.iter().find(|f| f.key == *k) {
                if let Some(val) = self.written(f, v, *kat, &mut written) {
                    out.fields.push(CField { key: k.clone(), at: *kat, val });
                }
            } else if let Some(child) = decl.entities.iter().find(|c| c.name == *k) {
                out.kinds.push(self.kind(child, v, *kat));
            } else {
                self.err(codes::UNDECLARED_KEY, *kat, format!("`{k}` is not a field or an Entity of {}", decl.name));
            }
        }
        self.required(&decl.fields, &written, at, &decl.name);
        // Canonical order is the declaration's, whatever the medium wrote (`spec/02` 4.1).
        out.fields.sort_by_key(|f| decl.fields.iter().position(|d| d.key == f.key));
        out.kinds.sort_by_key(|k| decl.entities.iter().position(|d| d.name == k.name));
        out
    }

    fn kind(&mut self, decl: &ir::Entity, raw: &Raw, at: At) -> CKind {
        let mut kind = CKind { name: decl.name.clone(), at, items: vec![] };
        match raw {
            Raw::Null(_) => {}
            Raw::Map { entries, .. } => {
                for (id, iat, v) in entries {
                    if !layout::is_instance_name(id) {
                        self.err(
                            codes::ID_INVALID,
                            *iat,
                            format!("`{id}` is not a valid name: use lowercase letters, digits and `-` between them"),
                        );
                    }
                    let ent = self.entity(decl, v, *iat);
                    kind.items.push(CChild { id: id.clone(), at: *iat, ent });
                }
            }
            other => self.err(
                codes::TYPE_MISMATCH,
                other.at(),
                format!("{} instances are a map keyed by their names, not {}", decl.name, other.describe()),
            ),
        }
        kind
    }

    /// A field's value; its key joins `written` when it has a value in canonical form, or a wrong value
    /// that was reported (a wrong value is reported once, as wrong, not also as missing). A value that
    /// normalizes to nothing, such as a group of empty sub-fields, is not written (`spec/02` 3.1).
    fn written(&mut self, f: &ir::Field, raw: &Raw, at: At, written: &mut Vec<(String, Option<At>)>) -> Option<CVal> {
        let before = self.diags.len();
        let val = self.value(f, raw);
        let has = val.is_some() || self.diags.len() > before;
        // An empty value keeps where it was written: a missing value is reported at its place (`D119`).
        written.push((f.key.clone(), (!has).then_some(at)));
        val
    }

    /// `written`: keys written with a value (see [`Self::written`]).
    fn required(&mut self, decls: &[ir::Field], written: &[(String, Option<At>)], at: At, owner: &str) {
        for f in decls.iter().filter(|f| f.required) {
            let place = match written.iter().find(|(k, _)| *k == f.key) {
                Some((_, None)) => continue,
                Some((_, Some(empty_at))) => *empty_at,
                None => at,
            };
            self.err(codes::REQUIRED_MISSING, place, format!("required field `{}` of {owner} has no value", f.key));
        }
    }

    fn sub_fields(&mut self, decls: &[ir::Field], entries: &[(String, At, Raw)], at: At, owner: &str) -> Vec<CField> {
        let mut out = Vec::new();
        let mut written = Vec::new();
        for (k, kat, v) in entries {
            match decls.iter().find(|f| f.key == *k) {
                Some(f) => {
                    if let Some(val) = self.written(f, v, *kat, &mut written) {
                        out.push(CField { key: k.clone(), at: *kat, val });
                    }
                }
                None => self.err(codes::UNDECLARED_KEY, *kat, format!("`{k}` is not a sub-field of `{owner}`")),
            }
        }
        self.required(decls, &written, at, &format!("`{owner}`"));
        out.sort_by_key(|f| decls.iter().position(|d| d.key == f.key));
        out
    }

    /// A field's value, or `None` when it is empty (or wrong, with a problem recorded).
    pub fn value(&mut self, f: &ir::Field, raw: &Raw) -> Option<CVal> {
        if !f.many {
            return self.single(f, raw);
        }
        match raw {
            Raw::Null(_) => None,
            Raw::Seq { items, .. } if items.is_empty() => None,
            Raw::Seq { items, .. } => {
                let mut out = Vec::new();
                for it in items {
                    let empty_map = matches!(it, Raw::Map { entries, .. } if entries.is_empty());
                    if blank(it) || empty_map {
                        self.err(codes::TYPE_MISMATCH, it.at(), format!("`{}` has an empty element: remove it", f.key));
                        continue;
                    }
                    let before = self.diags.len();
                    match self.single(f, it) {
                        Some(v) => out.push(Item { at: it.at(), val: v }),
                        None if self.diags.len() == before => {
                            self.err(codes::TYPE_MISMATCH, it.at(), format!("`{}` has an empty element: remove it", f.key));
                        }
                        None => {}
                    }
                }
                (!out.is_empty()).then_some(CVal::List(out))
            }
            other => {
                self.err(codes::TYPE_MISMATCH, other.at(), format!("`{}` is many: write a list, even for one value", f.key));
                None
            }
        }
    }

    fn mismatch(&mut self, f: &ir::Field, raw: &Raw) -> Option<CVal> {
        let what = match raw {
            Raw::Seq { items, .. } if items.is_empty() => "an empty list".to_string(),
            Raw::Map { entries, .. } if entries.is_empty() => "an empty map".to_string(),
            other => other.describe().to_string(),
        };
        self.err(codes::TYPE_MISMATCH, raw.at(), format!("`{}` is {}, not {what}", f.key, type_name(f)));
        None
    }

    fn single(&mut self, f: &ir::Field, raw: &Raw) -> Option<CVal> {
        if let Raw::Null(_) = raw {
            return None;
        }
        match f.kind.as_str() {
            "text" => match raw {
                // Trailing line breaks are not part of a text value: every medium can hold the rest (`D111`).
                Raw::Str { text, .. } => (!text.trim().is_empty()).then(|| CVal::Text(text.trim_end_matches(['\n', '\r']).to_string())),
                _ => self.mismatch(f, raw),
            },
            "number" => match raw {
                Raw::Str { text, .. } if text.trim().is_empty() => None,
                Raw::Str { text, plain: true, at } | Raw::Num { text, at } => match scalar::parse_number(text) {
                    Some(n) if scalar::integer_too_large(text, n) => {
                        let msg = format!("`{}` holds integers up to 2^53 (9007199254740992) exactly, not `{text}`", f.key);
                        self.err(codes::TYPE_MISMATCH, *at, msg);
                        None
                    }
                    Some(n) if !scalar::number_is_exact(text, n) => {
                        let msg = format!("`{}` cannot hold `{text}` without rounding: store high-precision values as text", f.key);
                        self.err(codes::TYPE_MISMATCH, *at, msg);
                        None
                    }
                    Some(n) => Some(CVal::Number(n)),
                    None => {
                        self.err(codes::TYPE_MISMATCH, *at, format!("`{}` is a number, not `{text}`", f.key));
                        None
                    }
                },
                Raw::Str { at, .. } => {
                    self.err(codes::TYPE_MISMATCH, *at, format!("`{}` is a number: write it without quotes", f.key));
                    None
                }
                _ => self.mismatch(f, raw),
            },
            "date" => match raw {
                Raw::Str { text, at, .. } => {
                    if text.trim().is_empty() {
                        return None;
                    }
                    if scalar::parse_date(text).is_some() {
                        Some(CVal::Date(text.clone()))
                    } else {
                        self.err(codes::TYPE_MISMATCH, *at, format!("`{}` is an ISO 8601 date (YYYY-MM-DD[THH:MM]), not `{text}`", f.key));
                        None
                    }
                }
                _ => self.mismatch(f, raw),
            },
            "ref" => match raw {
                Raw::Str { text, at, .. } => {
                    if text.trim().is_empty() {
                        return None;
                    }
                    match Address::parse(text) {
                        None => {
                            self.err(codes::REF_INVALID, *at, format!("`{text}` is not an address `<Entity>/<id>`"));
                            None
                        }
                        Some(a) if !f.targets.contains(&a.entity) => {
                            self.err(
                                codes::REF_INVALID,
                                *at,
                                format!("`{text}` points at {}, but `{}` takes {}", a.entity, f.key, f.targets.join(" | ")),
                            );
                            None
                        }
                        Some(_) => Some(CVal::Ref(text.clone())),
                    }
                }
                _ => self.mismatch(f, raw),
            },
            "choice" => match raw {
                Raw::Str { text, at, .. } => {
                    if text.trim().is_empty() {
                        return None;
                    }
                    self.option(f, text, *at, None)
                }
                Raw::Map { entries, .. } if entries.is_empty() => None,
                Raw::Map { entries, at } if entries.len() == 1 => {
                    let (k, kat, v) = &entries[0];
                    let _ = at;
                    self.option(f, k, *kat, Some(v))
                }
                Raw::Map { at, .. } => {
                    self.err(codes::TYPE_MISMATCH, *at, format!("`{}` is a choice: pick one option", f.key));
                    None
                }
                _ => self.mismatch(f, raw),
            },
            "group" => match raw {
                Raw::Map { entries, .. } if entries.is_empty() => None,
                Raw::Map { entries, at } => {
                    let fields = self.sub_fields(&f.fields, entries, *at, &f.key);
                    (!fields.is_empty()).then_some(CVal::Group(fields))
                }
                _ => self.mismatch(f, raw),
            },
            _ => None,
        }
    }

    fn option(&mut self, f: &ir::Field, key: &str, at: At, sub: Option<&Raw>) -> Option<CVal> {
        let Some(opt) = f.options.iter().find(|o| o.key == key) else {
            let keys: Vec<&str> = f.options.iter().map(|o| o.key.as_str()).collect();
            self.err(codes::CHOICE_UNKNOWN, at, format!("`{key}` is not an option of `{}`: {}", f.key, keys.join(" | ")));
            return None;
        };
        let fields = match sub {
            None | Some(Raw::Null(_)) => {
                self.required(&opt.fields, &[], at, &format!("`{}.{key}`", f.key));
                vec![]
            }
            Some(Raw::Map { entries, at: mat }) => {
                let _ = mat;
                self.sub_fields(&opt.fields, entries, at, &format!("{}.{key}", f.key))
            }
            Some(other) => {
                self.err(
                    codes::TYPE_MISMATCH,
                    other.at(),
                    format!("option `{key}` holds a map of its sub-fields, not {}", other.describe()),
                );
                vec![]
            }
        };
        Some(CVal::Choice { option: key.to_string(), fields })
    }
}

fn type_name(f: &ir::Field) -> String {
    match f.kind.as_str() {
        "ref" => format!("a ref to {}", f.targets.join(" | ")),
        "text" => "text".into(),
        "group" => "a group (a map of sub-fields)".into(),
        "choice" => "a choice".into(),
        other => format!("a {other}"),
    }
}

/// One `ref` value inside an instance.
#[derive(Debug, Clone, PartialEq)]
pub struct RefUse {
    /// Kind path of the field: `trip`, `Day.stay`, `payment.card.bank`.
    pub field_path: String,
    /// Where inside the instance: `` for root fields, `Day/day-1`, `travelers[0]`.
    pub child_path: String,
    pub target: String,
    pub at: At,
}

/// One leaf value inside an instance (for the index and search).
#[derive(Debug, Clone, PartialEq)]
pub struct Leaf {
    pub field_path: String,
    pub child_path: String,
    pub text: String,
    pub number: Option<f64>,
    pub at: At,
}

/// Walk every leaf of an instance in written order.
pub fn leaves(e: &CEnt) -> Vec<Leaf> {
    let mut out = Vec::new();
    walk_ent(e, "", "", &mut out);
    out
}

fn join(a: &str, b: &str, sep: char) -> String {
    if a.is_empty() { b.to_string() } else { format!("{a}{sep}{b}") }
}

fn walk_ent(e: &CEnt, kind_path: &str, child_path: &str, out: &mut Vec<Leaf>) {
    for f in &e.fields {
        walk_val(&f.val, &join(kind_path, &f.key, '.'), child_path, f.at, out);
    }
    for k in &e.kinds {
        for c in &k.items {
            walk_ent(&c.ent, &join(kind_path, &k.name, '.'), &join(child_path, &format!("{}/{}", k.name, c.id), '/'), out);
        }
    }
}

fn walk_val(v: &CVal, path: &str, child_path: &str, at: At, out: &mut Vec<Leaf>) {
    match v {
        CVal::Group(fields) => {
            for f in fields {
                walk_val(&f.val, &join(path, &f.key, '.'), child_path, f.at, out);
            }
        }
        CVal::Choice { option, fields } => {
            out.push(Leaf { field_path: path.to_string(), child_path: child_path.to_string(), text: option.clone(), number: None, at });
            for f in fields {
                walk_val(&f.val, &format!("{path}.{option}.{}", f.key), child_path, f.at, out);
            }
        }
        CVal::List(items) => {
            let last = path.rsplit('.').next().unwrap_or(path);
            for (i, it) in items.iter().enumerate() {
                let structured = matches!(it.val, CVal::Group(_) | CVal::Choice { .. });
                let cp = if structured { join(child_path, &format!("{last}[{i}]"), '/') } else { child_path.to_string() };
                walk_val(&it.val, path, &cp, it.at, out);
            }
        }
        CVal::Number(n) => out.push(Leaf {
            field_path: path.to_string(),
            child_path: child_path.to_string(),
            text: v.scalar_text().unwrap_or_default(),
            number: Some(*n),
            at,
        }),
        _ => out.push(Leaf {
            field_path: path.to_string(),
            child_path: child_path.to_string(),
            text: v.scalar_text().unwrap_or_default(),
            number: None,
            at,
        }),
    }
}

/// Every `ref` value of an instance with the declaration that holds it.
pub fn refs(decl: &ir::Entity, e: &CEnt) -> Vec<RefUse> {
    let mut out = Vec::new();
    let ref_paths = ref_field_paths(decl, "");
    for l in leaves(e) {
        if ref_paths.contains(&l.field_path) {
            out.push(RefUse { field_path: l.field_path, child_path: l.child_path, target: l.text, at: l.at });
        }
    }
    out
}

/// Kind paths of every `ref` field in a declaration.
pub fn ref_field_paths(decl: &ir::Entity, prefix: &str) -> Vec<String> {
    fn fields(fs: &[ir::Field], prefix: &str, out: &mut Vec<String>) {
        for f in fs {
            let p = join(prefix, &f.key, '.');
            if f.kind == "ref" {
                out.push(p.clone());
            }
            fields(&f.fields, &p, out);
            for o in &f.options {
                fields(&o.fields, &format!("{p}.{}", o.key), out);
            }
        }
    }
    let mut out = Vec::new();
    fields(&decl.fields, prefix, &mut out);
    for c in &decl.entities {
        out.extend(ref_field_paths(c, &join(prefix, &c.name, '.')));
    }
    out
}
