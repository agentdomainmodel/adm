//! JSON Schemas (`spec/04` 4): `schemas/*.json` match the Rust types, and instance schemas accept real data.
//! Regenerate the files with `ADM_WRITE_SCHEMAS=1 cargo test -p adm --test schemas`.

mod common;

use adm_core::command::{Anchor, Context, transfer};
use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schemas")
}

#[test]
fn report_schemas_match_the_types() {
    let write = std::env::var_os("ADM_WRITE_SCHEMAS").is_some();
    let mut stale = Vec::new();
    for (name, schema) in adm_core::schema::reports() {
        let text = serde_json::to_string_pretty(&schema).expect("json") + "\n";
        let path = dir().join(name);
        if write {
            std::fs::create_dir_all(dir()).expect("dir");
            std::fs::write(&path, &text).expect("write");
        } else if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            stale.push(name);
        }
    }
    assert!(stale.is_empty(), "schemas out of date: {stale:?} · run ADM_WRITE_SCHEMAS=1 cargo test -p adm --test schemas");
}

#[test]
fn real_instances_fit_their_instance_schemas() {
    let (_scratch, real) = common::fixture("real");
    let ctx = Context::new(real.join("self-dev"), Anchor::Explicit, None);
    for entity in ["DocSet", "FrictionCase", "Observation", "Provider", "ReferenceSystem", "Survey"] {
        let schema = adm_core::command::ir::instance_schema(&ctx, entity).expect("schema");
        let validator = jsonschema::validator_for(&schema).expect("valid schema");
        let (lines, n) = transfer::export(&ctx, entity).expect("export");
        assert!(n > 0);
        for line in lines.lines() {
            let mut v: serde_json::Value = serde_json::from_str(line).expect("line");
            v.as_object_mut().expect("object").remove("id");
            let errors: Vec<String> = validator.iter_errors(&v).map(|e| e.to_string()).collect();
            assert!(errors.is_empty(), "{entity}: {errors:?}\n{line}");
        }
        // A key the declaration does not have is rejected: the objects are closed.
        assert!(!validator.is_valid(&serde_json::json!({"no_such_key": 1})), "{entity}");
    }
}

/// `spec/04` 4: the IR carries the policies an Entity applies with `use`, upstream ones with their text,
/// and every declaration piece its place (`span`), invariants and where conditions included.
#[test]
fn ir_carries_applied_policies_and_spans() {
    let (_scratch, root) = common::fixture("spec04/spec04-2.1-model.in");
    let ctx = Context::new(root, Anchor::Explicit, None);
    let ir = serde_json::to_value(adm_core::command::ir::run(&ctx).expect("ir")).expect("json");
    let elements = ir["elements"].as_array().expect("elements");
    let entity = |name: &str| elements.iter().find(|e| e["kind"] == "entity" && e["name"] == name).expect("entity").clone();
    let all: Vec<serde_json::Value> = elements.iter().filter(|e| e["kind"] == "entity").cloned().collect();
    let user = elements.iter().find(|e| e["uses"].as_array().is_some_and(|u| u.iter().any(|x| x == "home.AskBeforeDelete"))).expect("user");
    let applied = user["applied_policies"].as_array().expect("applied_policies");
    let ask = applied.iter().find(|p| p["name"] == "AskBeforeDelete").expect("upstream policy");
    assert!(ask["rule"].as_str().is_some_and(|r| !r.is_empty()), "{ask}");
    assert!(ask["span"]["file"].as_str().is_some_and(|f| f.starts_with("home")), "{ask}");
    let _ = entity;
    let (_s2, search) = common::fixture("spec04/spec04-2.4-search.in");
    let ir2 = serde_json::to_value(adm_core::command::ir::run(&Context::new(search, Anchor::Explicit, None)).expect("ir")).expect("json");
    let conditions: usize = ir2["elements"]
        .as_array()
        .expect("elements")
        .iter()
        .flat_map(|e| e["specs"].as_array().cloned().unwrap_or_default())
        .map(|s| s["where"].as_array().map_or(0, Vec::len))
        .sum();
    assert!(conditions > 0);
    let all: Vec<serde_json::Value> =
        all.into_iter().chain(ir2["elements"].as_array().expect("elements").iter().filter(|e| e["kind"] == "entity").cloned()).collect();
    for e in &all {
        for inv in e["invariants"].as_array().into_iter().flatten() {
            assert!(inv["span"]["start_line"].as_u64().is_some(), "invariant without span: {inv}");
        }
        for s in e["specs"].as_array().into_iter().flatten() {
            for c in s["where"].as_array().into_iter().flatten() {
                assert!(c["span"]["start_line"].as_u64().is_some(), "condition without span: {c}");
            }
        }
    }
}

/// An upstream that cannot be opened: the IR says why its elements are `unknown` (`D117`).
#[test]
fn ir_names_upstreams_that_cannot_be_opened() {
    let (_scratch, root) = common::fixture("spec03/spec03-0-upstream-unopened.in");
    let ir = adm_core::command::ir::run(&Context::new(root, Anchor::Explicit, None)).expect("ir");
    assert!(ir.upstream_problems.iter().any(|d| d.code == "upstream-invalid"), "{:?}", ir.upstream_problems);
}
