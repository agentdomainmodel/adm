//! Conformance cases: fixture model roots and expected command output (`impl/architecture.md` 5).
//!
//! Each `tests/conformance/<area>/<case>.md` runs its commands in `<case>.in/`;
//! `<case>.toml` cases set an environment or a working directory of their own.

#[test]
fn conformance() {
    // Cases anchor by cwd unless they set ADM_ROOT. One inherited from the caller (an agent session sets it)
    // would anchor every case on that model, so run this test again without it.
    if std::env::var_os("ADM_ROOT").is_some() {
        let exe = std::env::current_exe().expect("test binary");
        let status = std::process::Command::new(exe).args(["conformance", "--exact"]).env_remove("ADM_ROOT").status().expect("rerun");
        assert!(status.success(), "conformance failed (run again without the inherited ADM_ROOT)");
        return;
    }
    trycmd::TestCases::new().default_bin_name("adm").case("../../tests/conformance/*/*.toml").case("../../tests/conformance/*/*.md");
}
