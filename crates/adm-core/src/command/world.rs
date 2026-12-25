//! The model's opened index (`spec/03` 3).

use super::CmdError;
use crate::index::{Index, Row};
use crate::instance::resolve::Target;
use crate::layout::Address;
use crate::model::{Model, ir};

pub struct World<'m> {
    pub model: &'m Model,
    pub own: Index,
}

fn index_error(e: crate::index::IndexError) -> CmdError {
    CmdError::cannot_run("index-error", e.to_string())
}

impl<'m> World<'m> {
    pub fn open(model: &'m Model) -> Result<World<'m>, CmdError> {
        let own = Index::open(model).map_err(index_error)?;
        Ok(World { model, own })
    }

    /// The Entity an address names in this model.
    pub fn entity_of(&self, a: &Address) -> Result<&'m ir::Entity, String> {
        self.model.entity(&a.entity).ok_or_else(|| format!("no root Entity `{}`", a.entity))
    }

    /// Where an address points (`spec/03` 4.1·4.3).
    pub fn target(&self, a: &Address) -> Result<Target, CmdError> {
        let Ok(e) = self.entity_of(a) else {
            return Ok(Target::Missing);
        };
        if e.repository.as_ref().is_some_and(|r| r.medium == "external") {
            return Ok(Target::External);
        }
        match self.find(a)? {
            Some(row) => Ok(Target::Found(row.place())),
            None => Ok(Target::Missing),
        }
    }

    /// Find an instance row by address.
    pub fn find(&self, a: &Address) -> Result<Option<Row>, CmdError> {
        if self.model.entity(&a.entity).is_none() {
            return Ok(None);
        }
        self.own.get(&a.entity, &a.id).map_err(index_error)
    }
}
