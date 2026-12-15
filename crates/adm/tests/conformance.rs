//! Conformance cases: fixture model roots and expected command output (`impl/architecture.md` 5).
//!
//! Each `tests/conformance/<area>/<case>.md` runs its commands in `<case>.in/`;
//! `<case>.toml` cases set an environment or a working directory of their own.

#[test]
fn conformance() {
    trycmd::TestCases::new()
        .default_bin_name("adm")
        .case("../../tests/conformance/*/*.toml")
        .case("../../tests/conformance/*/*.md");
}
