//! Conformance cases: fixture model roots and expected command output (`impl/architecture.md` 5).

#[test]
fn conformance() {
    trycmd::TestCases::new()
        .default_bin_name("adm")
        .case("../../tests/conformance/**/*.toml")
        .case("../../tests/conformance/**/*.md");
}
