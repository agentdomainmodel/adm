//! Media transitions keep every instance (`spec/02` 6): export → change the medium → import, through all three
//! media and back, on a copy of the real self-dev fixture. The canonical export must come back byte for byte.

mod common;

use adm_core::command::{Anchor, Context, transfer};
use std::path::Path;

/// Replace the `repository` declaration of one Entity.
fn set_medium(root: &Path, entity: &str, repo: &str) {
    let path = root.join(".adm/model.adm");
    let src = std::fs::read_to_string(&path).expect("model");
    let start = src.find(&format!("entity {entity} (")).expect("entity");
    let rel = src[start..].find("  repository ").expect("repository") + start;
    let line_end = src[rel..].find('\n').expect("eol") + rel;
    let end = if src[rel..line_end].ends_with('{') { src[rel..].find("\n  }\n").expect("block end") + rel + 4 } else { line_end };
    let out = format!("{}  repository {repo}{}", &src[..rel], &src[end..]);
    std::fs::write(path, out).expect("write");
}

fn remove_instances(root: &Path, entity: &str) {
    let _ = std::fs::remove_file(root.join(format!("adm_instances/{entity}.jsonl")));
    let _ = std::fs::remove_dir_all(root.join(format!("adm_instances/{entity}")));
}

#[test]
fn every_medium_round_trips() {
    let (_scratch, real) = common::fixture("real");
    let root = real.join("self-dev");
    let ctx = Context::new(root.clone(), Anchor::Explicit, None);
    let plans: &[(&str, &[&str])] = &[
        ("DocSet", &["jsonl", "markdown {\n    body house_style\n  }", "yaml"]),
        ("FrictionCase", &["jsonl", "yaml", "markdown {\n    body symptom diagnosis resolution\n  }"]),
        ("Observation", &["yaml", "markdown {\n    body claim\n  }", "jsonl"]),
    ];
    for (entity, route) in plans {
        let (first, n) = transfer::export(&ctx, entity).expect("export");
        assert!(n > 0, "{entity} has instances");
        for medium in route.iter() {
            let (data, _) = transfer::export(&ctx, entity).expect("export");
            remove_instances(&root, entity);
            set_medium(&root, entity, medium);
            let r = transfer::import(&ctx, entity, &data, "-", false).expect("import");
            assert!(!r.failed(), "{entity} → {medium}: {:?}", r.diagnostics);
            assert_eq!(r.imported, n);
            let c = adm_core::command::check::run(&ctx, &Default::default()).expect("check");
            assert_eq!(c.errors, 0, "{entity} → {medium}: {:?}", c.diagnostics);
        }
        let (last, _) = transfer::export(&ctx, entity).expect("export");
        assert_eq!(first, last, "{entity}: canonical data changed on the way");
    }
}
