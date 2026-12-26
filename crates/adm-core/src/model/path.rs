//! Field paths against a declaration: `status`, `travelers.name`,
//! `Day.Stop.place`, `payment.card.last4`.

use super::ir;
use crate::syntax::ast::CmpOp;
use crate::value::scalar;

/// One step of a resolved path.
#[derive(Debug, Clone, Copy)]
pub enum Step<'a> {
    Field(&'a ir::Field),
    Option(&'a ir::ChoiceOption),
    Entity(&'a ir::Entity),
}

/// What a path ends at.
#[derive(Debug, Clone, Copy)]
pub enum Target<'a> {
    Field(&'a ir::Field),
    Entity(&'a ir::Entity),
}

#[derive(Debug, Clone)]
pub struct Resolved<'a> {
    pub steps: Vec<Step<'a>>,
    pub target: Target<'a>,
}

/// Resolve a dotted path inside a root Entity's declaration.
pub fn resolve<'a>(entity: &'a ir::Entity, path: &str) -> Result<Resolved<'a>, String> {
    let mut steps = Vec::new();
    enum Scope<'a> {
        Entity(&'a ir::Entity),
        Fields(&'a [ir::Field]),
        Choice(&'a ir::Field),
        Scalar(&'a ir::Field),
    }
    let mut scope = Scope::Entity(entity);
    for seg in path.split('.') {
        scope = match scope {
            Scope::Entity(e) => {
                if let Some(f) = e.fields.iter().find(|f| f.key == seg) {
                    steps.push(Step::Field(f));
                    field_scope(f)
                } else if let Some(c) = e.entities.iter().find(|c| c.name == seg) {
                    steps.push(Step::Entity(c));
                    Scope::Entity(c)
                } else {
                    return Err(format!("`{seg}` is not a field or an Entity of {}", e.name));
                }
            }
            Scope::Fields(fields) => match fields.iter().find(|f| f.key == seg) {
                Some(f) => {
                    steps.push(Step::Field(f));
                    field_scope(f)
                }
                None => return Err(format!("`{seg}` is not a declared sub-field")),
            },
            Scope::Choice(f) => match f.options.iter().find(|o| o.key == seg) {
                Some(o) => {
                    steps.push(Step::Option(o));
                    Scope::Fields(&o.fields)
                }
                None => return Err(format!("`{seg}` is not an option of `{}`", f.key)),
            },
            Scope::Scalar(f) => return Err(format!("`{}` is a {} field and has no `{seg}`", f.key, f.kind)),
        };
    }
    fn field_scope(f: &ir::Field) -> Scope<'_> {
        match f.kind.as_str() {
            "group" => Scope::Fields(&f.fields),
            "choice" => Scope::Choice(f),
            _ => Scope::Scalar(f),
        }
    }
    let target = match steps.last() {
        Some(Step::Field(f)) => Target::Field(f),
        Some(Step::Entity(e)) => Target::Entity(e),
        Some(Step::Option(_)) => return Err(format!("`{path}` ends at an option: write `<choice> = <option>`")),
        None => return Err("empty path".into()),
    };
    Ok(Resolved { steps, target })
}

/// One step of a resolved query path (which may also end at an Entity's `id`).
#[derive(Debug, Clone, Copy)]
pub enum QueryStep<'a> {
    Field(&'a ir::Field),
    Option(&'a ir::ChoiceOption),
    Entity(&'a ir::Entity),
    Id,
}

/// What a query path ends at (`--where`, `spec where`, `--show`).
#[derive(Debug, Clone, Copy)]
pub enum QueryTarget<'a> {
    Field(&'a ir::Field),
    Entity(&'a ir::Entity),
    Id,
}

#[derive(Debug, Clone)]
pub struct QueryResolved<'a> {
    pub steps: Vec<QueryStep<'a>>,
    pub target: QueryTarget<'a>,
}

impl QueryResolved<'_> {
    /// Whether any step along the path can yield multiple values per root instance
    /// (a child `Entity` or a `many` field).
    pub fn is_many(&self) -> bool {
        self.steps.iter().any(|s| match s {
            QueryStep::Entity(_) => true,
            QueryStep::Field(f) => f.many,
            QueryStep::Option(_) | QueryStep::Id => false,
        })
    }
}

/// Resolve a dotted query path inside a root Entity's declaration, allowing `id` and `<Child>.id`.
pub fn resolve_query<'a>(entity: &'a ir::Entity, path: &str) -> Result<QueryResolved<'a>, String> {
    let mut steps = Vec::new();
    enum Scope<'a> {
        Entity(&'a ir::Entity),
        Fields(&'a [ir::Field]),
        Choice(&'a ir::Field),
        Scalar(&'a ir::Field),
        Id,
    }
    let mut scope = Scope::Entity(entity);
    for seg in path.split('.') {
        scope = match scope {
            Scope::Entity(e) => {
                if seg == "id" {
                    steps.push(QueryStep::Id);
                    Scope::Id
                } else if let Some(f) = e.fields.iter().find(|f| f.key == seg) {
                    steps.push(QueryStep::Field(f));
                    field_scope(f)
                } else if let Some(c) = e.entities.iter().find(|c| c.name == seg) {
                    steps.push(QueryStep::Entity(c));
                    Scope::Entity(c)
                } else {
                    return Err(format!("`{seg}` is not a field or an Entity of {}", e.name));
                }
            }
            Scope::Fields(fields) => match fields.iter().find(|f| f.key == seg) {
                Some(f) => {
                    steps.push(QueryStep::Field(f));
                    field_scope(f)
                }
                None => return Err(format!("`{seg}` is not a declared sub-field")),
            },
            Scope::Choice(f) => match f.options.iter().find(|o| o.key == seg) {
                Some(o) => {
                    steps.push(QueryStep::Option(o));
                    Scope::Fields(&o.fields)
                }
                None => return Err(format!("`{seg}` is not an option of `{}`", f.key)),
            },
            Scope::Scalar(f) => return Err(format!("`{}` is a {} field and has no `{seg}`", f.key, f.kind)),
            Scope::Id => return Err(format!("`id` has no `{seg}`")),
        };
    }
    fn field_scope(f: &ir::Field) -> Scope<'_> {
        match f.kind.as_str() {
            "group" => Scope::Fields(&f.fields),
            "choice" => Scope::Choice(f),
            _ => Scope::Scalar(f),
        }
    }
    let target = match steps.last() {
        Some(QueryStep::Field(f)) => QueryTarget::Field(f),
        Some(QueryStep::Entity(e)) => QueryTarget::Entity(e),
        Some(QueryStep::Id) => QueryTarget::Id,
        Some(QueryStep::Option(_)) => return Err(format!("`{path}` ends at an option: write `<choice> = <option>`")),
        None => return Err("empty path".into()),
    };
    Ok(QueryResolved { steps, target })
}

/// Check that an operator and value fit the field (or `id`) the path ends at.
pub fn check_condition(entity: &ir::Entity, path: &str, op: CmpOp, value: Option<&str>) -> Result<(), String> {
    let r = resolve_query(entity, path)?;
    let presence = matches!(op, CmpOp::Exists | CmpOp::Absent);
    match r.target {
        QueryTarget::Id => {
            if !matches!(op, CmpOp::Eq | CmpOp::Ne) {
                return Err(format!("`{path}` is an instance id: use = or !="));
            }
        }
        QueryTarget::Entity(e) => {
            if !presence {
                return Err(format!("`{}` is an Entity: use exists or absent", e.name));
            }
        }
        QueryTarget::Field(f) => {
            if presence {
                return Ok(());
            }
            let v = value.unwrap_or_default();
            let ordered = matches!(op, CmpOp::Gt | CmpOp::Ge | CmpOp::Lt | CmpOp::Le);
            match f.kind.as_str() {
                "group" => return Err(format!("`{}` is a group: use exists or absent, or a path to a sub-field", f.key)),
                "choice" => {
                    if ordered {
                        return Err(format!("`{}` is a choice: use = or !=", f.key));
                    }
                    if !f.options.iter().any(|o| o.key == v) {
                        return Err(format!("`{v}` is not an option of `{}`", f.key));
                    }
                }
                "text" => {
                    if ordered {
                        return Err(format!("`{}` is text: use = or != (pattern for partial matches)", f.key));
                    }
                }
                "ref" => {
                    if ordered {
                        return Err(format!("`{}` is ref: use = or != (pattern for partial matches)", f.key));
                    }
                    let Some(addr) = crate::layout::Address::parse(v) else {
                        return Err(format!("`{v}` is not an address `<Entity>/<id>`"));
                    };
                    if !f.targets.contains(&addr.entity) {
                        return Err(format!("`{}` targets {}, not `{}`", f.key, f.targets.join(" | "), addr.entity));
                    }
                }
                "number" if scalar::parse_number(v).is_none() => {
                    return Err(format!("`{v}` is not a number"));
                }
                "date" if scalar::parse_date(v).is_none() => {
                    return Err(format!("`{v}` is not an ISO 8601 date"));
                }
                _ => {}
            }
        }
    }
    Ok(())
}
