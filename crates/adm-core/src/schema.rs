//! JSON Schemas: the IR and every `--json` report (generated from the Rust types, `spec/04` 4),
//! and the canonical form of one Entity (`adm ir --instance-schema`).

use crate::model::ir;
use serde_json::{Map, Value, json};

/// `(file name, schema)` for every report a host receives. Written to `schemas/*.json`.
pub fn reports() -> Vec<(&'static str, Value)> {
    fn s<T: schemars::JsonSchema>() -> Value {
        serde_json::to_value(schemars::schema_for!(T)).unwrap_or(Value::Null)
    }
    use crate::command as c;
    vec![
        ("ir.json", s::<c::ir::IrReport>()),
        ("brief.json", s::<c::brief::BriefReport>()),
        ("model.json", s::<c::modelview::ModelReport>()),
        ("read.json", s::<c::read::ReadReport>()),
        ("search.json", s::<c::search::SearchReport>()),
        ("check.json", s::<c::check::CheckReport>()),
        ("impact.json", s::<c::impact::ImpactReport>()),
        ("import.json", s::<c::transfer::ImportReport>()),
        ("op.json", s::<c::op::OpReport>()),
        ("error.json", s::<c::ErrorReport>()),
    ]
}

const DATE: &str = r"^\d{4}-\d{2}-\d{2}(T\d{2}:\d{2}(:\d{2}(\.\d{1,9})?)?(Z|[+-]\d{2}:\d{2})?)?$";
const NAME: &str = r"^[a-z0-9]+(-[a-z0-9]+)*$";

fn annotate(mut v: Map<String, Value>, title: &str, description: Option<&str>) -> Value {
    v.insert("title".into(), json!(title));
    if let Some(d) = description {
        v.insert("description".into(), json!(d));
    }
    Value::Object(v)
}

fn fields_object(fields: &[ir::Field], children: &[ir::Entity], qualify: &dyn Fn(&str) -> String) -> Map<String, Value> {
    let mut props = Map::new();
    let mut required = Vec::new();
    for f in fields {
        props.insert(f.key.clone(), field(f, qualify));
        if f.required {
            required.push(json!(f.key));
        }
    }
    for c in children {
        let child = Value::Object(fields_object(&c.fields, &c.entities, qualify));
        props.insert(
            c.name.clone(),
            annotate(
                serde_json::from_value(json!({
                    "type": "object",
                    "propertyNames": {"pattern": NAME},
                    "additionalProperties": annotate(child.as_object().cloned().unwrap_or_default(), &c.title, Some(&c.summary)),
                }))
                .unwrap_or_default(),
                &c.title,
                Some(&c.summary),
            ),
        );
    }
    let mut obj = Map::new();
    obj.insert("type".into(), json!("object"));
    obj.insert("properties".into(), Value::Object(props));
    if !required.is_empty() {
        obj.insert("required".into(), Value::Array(required));
    }
    obj.insert("additionalProperties".into(), json!(false));
    obj
}

fn scalar(f: &ir::Field, qualify: &dyn Fn(&str) -> String) -> Value {
    match f.kind.as_str() {
        "number" => json!({"type": "number"}),
        "date" => json!({"type": "string", "pattern": DATE}),
        "ref" => {
            let alts: Vec<String> = f.targets.iter().map(|t| regex::escape(&qualify(t))).collect();
            json!({"type": "string", "pattern": format!("^({})/.+$", alts.join("|"))})
        }
        "group" => Value::Object(fields_object(&f.fields, &[], qualify)),
        "choice" => {
            let mut one_of = Vec::new();
            for o in &f.options {
                let sub = fields_object(&o.fields, &[], qualify);
                let needs = o.fields.iter().any(|x| x.required);
                if !needs {
                    one_of.push(annotate(
                        serde_json::from_value(json!({"const": o.key})).unwrap_or_default(),
                        &o.title,
                        o.description.as_deref(),
                    ));
                }
                if !o.fields.is_empty() {
                    let mut wrap = Map::new();
                    wrap.insert(o.key.clone(), Value::Object(sub));
                    one_of.push(annotate(
                        serde_json::from_value(json!({
                            "type": "object",
                            "properties": wrap,
                            "required": [o.key],
                            "additionalProperties": false,
                        }))
                        .unwrap_or_default(),
                        &o.title,
                        o.description.as_deref(),
                    ));
                }
            }
            json!({ "oneOf": one_of })
        }
        _ => json!({"type": "string"}),
    }
}

fn field(f: &ir::Field, qualify: &dyn Fn(&str) -> String) -> Value {
    let one = scalar(f, qualify);
    let v = if f.many { json!({"type": "array", "minItems": 1, "items": one}) } else { one };
    annotate(v.as_object().cloned().unwrap_or_default(), &f.title, f.description.as_deref())
}

/// JSON Schema (Draft 2020-12) of an Entity's canonical form: closed objects, `title` and `description`
/// from the declaration (`spec/04` 4). `"id"` is not part of the canonical form.
pub fn instance_schema(e: &ir::Entity, qualify: &dyn Fn(&str) -> String) -> Value {
    let mut obj = Map::new();
    obj.insert("$schema".into(), json!("https://json-schema.org/draft/2020-12/schema"));
    obj.insert("title".into(), json!(e.title));
    obj.insert("description".into(), json!(e.summary));
    obj.extend(fields_object(&e.fields, &e.entities, qualify));
    Value::Object(obj)
}
