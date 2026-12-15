//! Every stable diagnostic code is produced by at least one conformance case (`impl/architecture.md` 5).

use std::path::Path;

/// Codes whose milestone has not been built yet. Shrinks to nothing by the first release.
const PENDING: &[&str] = &[
    "undeclared-entry",
    "orphan-attachment",
    "parse-error",
    "duplicate-key",
    "markdown-structure",
    "id-invalid",
    "id-duplicate",
    "undeclared-key",
    "required-missing",
    "type-mismatch",
    "choice-unknown",
    "ref-invalid",
    "ref-missing",
    "ref-unchecked",
    "external-get-failed",
    "external-get-skipped",
    "upstream-unavailable",
];

fn collect(dir: &Path, out: &mut String) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            if !p.extension().is_some_and(|x| x == "in") {
                collect(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "md" || x == "stdout" || x == "stderr") {
            out.push_str(&std::fs::read_to_string(&p).unwrap_or_default());
        }
    }
}

#[test]
fn every_code_has_a_case() {
    let mut all = String::new();
    collect(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance"), &mut all);
    let missing: Vec<&str> = adm_core::diag::codes::ALL
        .iter()
        .copied()
        .filter(|c| !PENDING.contains(c))
        .filter(|c| !all.contains(&format!(" {c} ")) && !all.contains(&format!("\"{c}\"")))
        .collect();
    assert!(missing.is_empty(), "codes without a conformance case: {missing:?}");
    let done: Vec<&str> = PENDING.iter().copied().filter(|c| all.contains(&format!(" {c} "))).collect();
    assert!(done.is_empty(), "remove from PENDING, they have cases now: {done:?}");
}
