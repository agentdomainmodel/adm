//! `ref-cycle` is judged per group of Entities that reach each other, in time linear in the references
//! (`spec/01` 5.2, `D120`). Listing every simple path took 16 s for 30 Entities with no cycle at all.

mod common;

use adm_core::model::{LoadOptions, Model};
use std::time::{Duration, Instant};

#[test]
fn many_acyclic_references_open_fast() {
    let s = common::Scratch::new("cycles");
    let root = s.path().join("m");
    std::fs::create_dir_all(root.join(".adm")).expect("dir");
    let n = 60;
    let mut m = String::from("model many (많은 참조) {\n  summary 순환 없는 참조가 많다.\n}\n\n");
    for i in 0..n {
        m.push_str(&format!("entity E{i} (e) {{\n  summary s\n  identity i\n  repository yaml\n"));
        // Each refers to three of the next four: no cycle, very many paths.
        for (k, d) in [1, 2, 4].iter().enumerate() {
            if i + d < n {
                m.push_str(&format!("  r{k} (r) ref E{}\n", i + d));
            }
        }
        m.push_str("}\n\n");
    }
    std::fs::write(root.join(".adm/model.adm"), m).expect("model");
    let t = Instant::now();
    let model = Model::load(&root, &LoadOptions::default()).expect("load");
    let took = t.elapsed();
    assert!(model.diagnostics.iter().all(|d| d.code != "ref-cycle"), "{:?}", model.diagnostics);
    assert!(took < Duration::from_secs(2), "opening the model took {took:?}");
}
