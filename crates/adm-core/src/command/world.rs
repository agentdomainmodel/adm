//! The own model's index and its upstreams' indexes, opened on demand (`spec/03` 3).

use super::CmdError;
use crate::index::{Index, Row};
use crate::instance::resolve::Target;
use crate::layout::Address;
use crate::model::{Model, ir};
use std::cell::OnceCell;
use std::collections::BTreeMap;

pub struct World<'m> {
    pub model: &'m Model,
    pub own: Index,
    upstreams: BTreeMap<String, OnceCell<Result<Index, String>>>,
}

/// An instance found through an index, with the model that declares it.
pub struct Found<'w> {
    pub row: Row,
    pub owner: &'w Model,
    pub prefix: String,
}

fn index_error(e: crate::index::IndexError) -> CmdError {
    CmdError::cannot_run("index-error", e.to_string())
}

impl<'m> World<'m> {
    pub fn open(model: &'m Model) -> Result<World<'m>, CmdError> {
        let own = Index::open(model).map_err(index_error)?;
        let upstreams = model.upstreams.iter().map(|u| (u.alias.clone(), OnceCell::new())).collect();
        Ok(World { model, own, upstreams })
    }

    /// The upstream model if it is usable (opened without declaration errors).
    pub fn upstream_model(&self, alias: &str) -> Result<&'m Model, String> {
        let slot = self.model.upstream(alias).ok_or_else(|| format!("no upstream `{alias}`"))?;
        match &slot.model {
            Ok(m) if !m.has_errors() => Ok(m.as_ref()),
            Ok(_) => Err(format!("upstream `{alias}` has declaration errors")),
            Err(e) => Err(format!("upstream `{alias}` cannot be read: {e}")),
        }
    }

    /// The upstream's index, synced on first use (in memory if its root is read-only).
    pub fn upstream_index(&self, alias: &str) -> Result<&Index, String> {
        let cell = self.upstreams.get(alias).ok_or_else(|| format!("no upstream `{alias}`"))?;
        cell.get_or_init(|| {
            let m = self.upstream_model(alias)?;
            Index::open(m).map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(|e| e.clone())
    }

    /// The model and Entity an address names, from the own model's point of view.
    pub fn entity_of(&self, a: &Address) -> Result<(&'m Model, &'m ir::Entity), String> {
        let owner = match &a.alias {
            None => self.model,
            Some(alias) => self.upstream_model(alias)?,
        };
        owner.entity(&a.entity).map(|e| (owner, e)).ok_or_else(|| format!("no root Entity `{}`", a.qualified_entity()))
    }

    /// Where an address points (`spec/03` 4.1·4.3).
    pub fn target(&self, a: &Address) -> Target {
        let (_, e) = match self.entity_of(a) {
            Ok(x) => x,
            Err(why) if a.alias.is_some() && !why.starts_with("no root") => return Target::Unavailable(why),
            Err(_) => return Target::Missing,
        };
        if e.repository.as_ref().is_some_and(|r| r.medium == "external") {
            return Target::External;
        }
        match self.find(a) {
            Ok(Some(f)) => Target::Found(f.row.location(&f.prefix)),
            Ok(None) => Target::Missing,
            Err(why) => Target::Unavailable(why),
        }
    }

    /// Find an instance row by address.
    pub fn find(&self, a: &Address) -> Result<Option<Found<'m>>, String> {
        let (owner, _) = self.entity_of(a)?;
        let ix = match &a.alias {
            None => &self.own,
            Some(alias) => self.upstream_index(alias)?,
        };
        let row = ix.get(&a.entity, &a.id).map_err(|e| e.to_string())?;
        Ok(row.map(|row| Found { row, owner, prefix: ix.prefix().to_string() }))
    }
}
