//! What cannot be read is a diagnostic, not "nothing" (`D117`, `impl/architecture.md` 1 principle 7):
//! folders and files the process may not read, made so with permissions.

#![cfg(unix)]

mod common;

use adm_core::command::{Anchor, Context, check, read, search, transfer};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn chmod(p: &Path, mode: u32) {
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).expect("chmod");
}

fn model(root: &Path) {
    std::fs::create_dir_all(root.join(".adm")).expect("dir");
    std::fs::create_dir_all(root.join("adm_instances/Note")).expect("dir");
    std::fs::create_dir_all(root.join("adm_instances/Card")).expect("dir");
    std::fs::write(
        root.join(".adm/model.adm"),
        "model m (모델) {\n  summary s\n}\n\nentity Note (메모) {\n  summary s\n  identity i\n  repository yaml\n  t (글) text\n}\n\nentity Card (카드) {\n  summary s\n  identity i\n  repository yaml\n  t (글) text\n}\n",
    )
    .expect("model");
    std::fs::write(root.join("adm_instances/Note/a.yaml"), "t: 읽힌다\n").expect("a");
    std::fs::write(root.join("adm_instances/Note/locked.yaml"), "t: 못 읽는다\n").expect("locked");
    std::fs::write(root.join("adm_instances/Card/c.yaml"), "t: 카드\n").expect("c");
}

#[test]
fn unreadable_files_and_folders_are_reported() {
    if std::env::var("USER").as_deref() == Ok("root") {
        return; // root reads everything: permissions cannot make the case
    }
    let s = common::Scratch::new("unreadable");
    let root = s.path().join("m");
    model(&root);
    chmod(&root.join("adm_instances/Note/locked.yaml"), 0o000);
    chmod(&root.join("adm_instances/Card"), 0o000);
    let ctx = Context::new(root.clone(), Anchor::Explicit, None);
    let c = check::run(&ctx, &Default::default()).expect("check");
    let lines: Vec<String> = c.diagnostics.iter().map(|d| d.line_text()).collect();
    let restore = || {
        chmod(&root.join("adm_instances/Note/locked.yaml"), 0o644);
        chmod(&root.join("adm_instances/Card"), 0o755);
    };
    let found_file = lines.iter().any(|l| l.contains("Note/locked.yaml") && l.contains("parse-error"));
    let found_dir = lines.iter().any(|l| l.contains("adm_instances/Card") && l.contains("cannot read"));
    let sr = search::run(&ctx, &search::SearchArgs { entities: vec!["Note".into()], count: true, ..Default::default() }).expect("search");
    let rd = read::run(
        &ctx,
        &read::ReadArgs { address: "Note/locked".into(), inside: None, depth: read::Depth::N(1), offset: 0, limit: None, all: false },
    );
    let imp = transfer::import(&ctx, "Card", "{\"id\":\"c\",\"t\":\"덮어쓰기\"}\n", "-", true).expect("import");
    // A SKILL.md that cannot be read: impact says its mentions are missing.
    std::fs::create_dir_all(root.join(".adm/skills/s")).expect("dir");
    std::fs::write(root.join(".adm/skills/s/SKILL.md"), "---\nname: s\ndescription: d\n---\nNote\n").expect("skill");
    let src = std::fs::read_to_string(root.join(".adm/model.adm")).expect("model");
    std::fs::write(root.join(".adm/model.adm"), format!("{src}\nservice s (스킬) {{\n  skill .adm/skills/s\n}}\n")).expect("model");
    chmod(&root.join(".adm/skills/s/SKILL.md"), 0o000);
    let ir = adm_core::command::impact::run(&ctx, "Note", false).expect("impact");
    chmod(&root.join(".adm/skills/s/SKILL.md"), 0o644);
    restore();
    assert!(
        ir.notes.iter().any(|n| matches!(n, adm_core::command::Note::SkillUnreadable { .. })),
        "impact names the unreadable SKILL.md: {:?}",
        ir.notes
    );
    assert!(found_file, "the unreadable file: {lines:?}");
    assert!(found_dir, "the unreadable folder: {lines:?}");
    assert_eq!(sr.not_indexed, 1, "the unreadable file is not indexed and counted");
    assert!(rd.is_err_and(|e| e.message.contains("parse error")), "read says it cannot read the file");
    assert!(imp.failed(), "import cannot tell whether Card/c exists: {:?}", imp.diagnostics);
}

/// A model root whose `.adm/` cannot be looked at is not "no model root": the CLI and `adm serve`
/// say what blocked it, as an `io-error`.
#[test]
fn an_anchor_that_cannot_be_looked_at_is_not_missing() {
    if std::env::var("USER").as_deref() == Ok("root") {
        return;
    }
    let s = common::Scratch::new("anchor");
    let root = s.path().join("m");
    model(&root);
    // Without search permission on the root, `<root>/.adm` cannot even be stat-ed.
    chmod(&root, 0o600);
    let cli = std::process::Command::new(env!("CARGO_BIN_EXE_adm"))
        .arg("check")
        .env("ADM_ROOT", &root)
        .current_dir(s.path())
        .output()
        .expect("cli");
    chmod(&root, 0o755);
    let err = String::from_utf8_lossy(&cli.stderr);
    assert_eq!(cli.status.code(), Some(2), "{err}");
    assert!(err.starts_with("error io-error ADM_ROOT points at "), "{err}");
    assert!(err.contains(".adm cannot be read: Permission denied"), "{err}");
}
