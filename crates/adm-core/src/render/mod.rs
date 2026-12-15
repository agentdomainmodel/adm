//! Reports → text (markdown). JSON is the reports' `serde` form (`spec/04` 0·4).

use crate::command::check::{CheckReport, GUARD};
use crate::command::plural;
use std::fmt::Write;

/// `adm check` text: one line per problem, then the count (`spec/04` 2.5).
pub fn check(r: &CheckReport) -> String {
    let mut s = String::new();
    let shown = if r.guard {
        r.diagnostics.len().min(GUARD)
    } else {
        r.diagnostics.len()
    };
    for d in &r.diagnostics[..shown] {
        let _ = writeln!(s, "{}", d.line_text());
    }
    if shown < r.diagnostics.len() {
        let _ = writeln!(
            s,
            "→ truncated: showing 1-{shown} of {} problems · next: --all",
            r.diagnostics.len()
        );
    }
    for n in &r.notes {
        let _ = writeln!(s, "→ {n}");
    }
    let _ = writeln!(
        s,
        "→ {}, {}",
        plural(r.errors, "error", "errors"),
        plural(r.warnings, "warning", "warnings")
    );
    s
}
