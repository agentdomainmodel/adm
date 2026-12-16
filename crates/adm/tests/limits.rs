//! Input safety limits (`spec/04` 0.3, `D114`): just under the nesting limit everything still works on an
//! ordinary 2 MiB thread stack (a host links the core into its own threads, `spec/05` 1), and the rest of
//! the engine (IR, checks, canonical form) never recurses deeper than the parsers let in.

mod common;

use adm_core::command::{Anchor, Context};

const DEPTH: usize = adm_core::limits::MAX_DEPTH - 1;

fn model(root: &std::path::Path) {
    std::fs::create_dir_all(root.join(".adm")).expect("dir");
    std::fs::create_dir_all(root.join("adm_instances")).expect("dir");
    let mut s =
        String::from("model deep (깊이) {\n  summary 깊은 선언\n}\n\nentity J (줄) {\n  summary s\n  identity i\n  repository jsonl\n");
    s.push_str("  t (글) text many\n");
    // Groups nested to the limit inside a root Entity (the root block counts as one level).
    for i in 0..DEPTH - 1 {
        s.push_str(&format!("g{i} (g) group {{\n"));
    }
    s.push_str("x (x) text\n");
    s.push_str(&"}\n".repeat(DEPTH - 1));
    s.push_str("}\n");
    std::fs::write(root.join(".adm/model.adm"), s).expect("model");
    let mut v = String::from("\"leaf\"");
    for _ in 0..DEPTH - 1 {
        v = format!("[{v}]");
    }
    let mut g = String::from("{\"x\":\"leaf\"}");
    for i in (0..DEPTH - 1).rev() {
        if i > 0 {
            g = format!("{{\"g{i}\":{g}}}");
        }
    }
    let line = format!("{{\"id\":\"a\",\"t\":{v},\"g0\":{g}}}\n");
    std::fs::write(root.join("adm_instances/J.jsonl"), line).expect("jsonl");
}

#[test]
fn just_under_the_limit_runs_on_a_small_stack() {
    let s = common::Scratch::new("limits");
    let root = s.path().join("m");
    model(&root);
    let r = root.clone();
    let handle = std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(move || {
            let ctx = Context::new(r, Anchor::Explicit, None);
            let ir = adm_core::command::ir::run(&ctx).expect("ir");
            let check = adm_core::command::check::run(&ctx, &Default::default()).expect("check");
            let (out, n) = adm_core::command::transfer::export(&ctx, "J").map_err(|e| e.message).unwrap_or_default();
            (ir.declaration_errors, check.diagnostics.iter().map(|d| d.line_text()).collect::<Vec<_>>(), out.len(), n)
        })
        .expect("spawn");
    let (decl_errors, diags, _, _) = handle.join().expect("no stack overflow just under the limit");
    assert_eq!(decl_errors, 0);
    // Values nested past what the declaration says are type errors, never a crash.
    assert!(diags.iter().all(|d| !d.contains("nested deeper")), "{diags:?}");
}
