//! Does an address exist? Local instances, used upstream instances, external stores (`spec/03` 4.1·4.3).

use super::{Instance, Store};
use crate::diag::{Diagnostic, codes};
use crate::layout::Address;
use crate::model::Model;
use crate::value::canon;
use std::cell::RefCell;
use std::collections::BTreeMap;

/// What an address points at.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// A file instance, with its location.
    Found(String),
    Missing,
    /// An external store: only the address shape and Entity kind are checked by default.
    External,
    /// The upstream model cannot be used (missing or with declaration errors).
    Unavailable(String),
    /// Not followed: an upstream of an upstream (`spec/01` 6).
    Unchecked,
}

/// Resolves addresses from one model's point of view.
pub struct Resolver<'a> {
    pub model: &'a Model,
    pub local: &'a Store,
    upstream: RefCell<BTreeMap<(String, String), Store>>,
}

impl<'a> Resolver<'a> {
    pub fn new(model: &'a Model, local: &'a Store) -> Self {
        Resolver { model, local, upstream: RefCell::new(BTreeMap::new()) }
    }

    pub fn target(&self, a: &Address) -> Target {
        match &a.alias {
            None => {
                let Some(e) = self.model.entity(&a.entity) else { return Target::Missing };
                if e.repository.as_ref().is_some_and(|r| r.medium == "external") {
                    return Target::External;
                }
                match self.local.get(&a.entity, &a.id) {
                    Some(i) => Target::Found(i.location()),
                    None => Target::Missing,
                }
            }
            Some(alias) => {
                if !self.model.upstreams_opened {
                    return Target::Unchecked; // an upstream's own upstream is not followed
                }
                let Some(slot) = self.model.upstream(alias) else { return Target::Missing };
                let up = match &slot.model {
                    Ok(m) if !m.has_errors() => m,
                    Ok(_) => return Target::Unavailable(format!("upstream `{alias}` has declaration errors")),
                    Err(e) => return Target::Unavailable(format!("upstream `{alias}` cannot be read: {e}")),
                };
                let Some(e) = up.entity(&a.entity) else { return Target::Missing };
                if e.repository.as_ref().is_some_and(|r| r.medium == "external") {
                    return Target::External;
                }
                let key = (alias.clone(), a.entity.clone());
                let mut cache = self.upstream.borrow_mut();
                let store = cache.entry(key).or_insert_with(|| Store::load_entity(up, &a.entity));
                match store.get(&a.entity, &a.id) {
                    Some(i) => Target::Found(i.location()),
                    None => Target::Missing,
                }
            }
        }
    }

    /// Reference problems of one instance (`ref-missing`, `upstream-unavailable`, `ref-unchecked`).
    pub fn check_refs(&self, model: &Model, inst: &Instance) -> Vec<Diagnostic> {
        let Some(decl) = model.entity(&inst.entity) else { return vec![] };
        let mut out = Vec::new();
        for r in canon::refs(decl, &inst.data) {
            let Some(addr) = Address::parse(&r.target) else { continue };
            let at = r.at;
            let d = |code: &str, msg: String| Diagnostic::error(code, inst.file.clone(), at.line, Some(at.col), msg);
            match self.target(&addr) {
                Target::Found(_) | Target::External => {}
                Target::Missing => {
                    out.push(d(codes::REF_MISSING, format!("`{}` points at {}, which does not exist", r.field_path, r.target)))
                }
                Target::Unavailable(why) => {
                    out.push(d(codes::UPSTREAM_UNAVAILABLE, format!("`{}` → {} cannot be checked: {why}", r.field_path, r.target)))
                }
                Target::Unchecked => out.push(Diagnostic::warning(
                    codes::REF_UNCHECKED,
                    inst.file.clone(),
                    at.line,
                    Some(at.col),
                    format!("`{}` → {} points into an upstream of an upstream: not checked", r.field_path, r.target),
                )),
            }
        }
        out
    }
}
