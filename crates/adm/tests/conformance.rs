//! Conformance cases: fixture model roots and expected command output.
//!
//! Each `tests/conformance/<area>/<case>.md` runs its commands in `<case>.in/`;
//! `<case>.toml` cases set an environment or a working directory of their own.
//!
//! The cases run from a copy of `tests/conformance/` whose files all carry one modification time
//! (`common::FIXTURE_MTIME`), so outputs ordered by time do not follow checkout timing. Failures name the
//! copy's path; the case is the same path under `tests/conformance/`. `TRYCMD=overwrite` writes the new
//! expected outputs back into `tests/conformance/`.

mod common;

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
    let scratch = common::Scratch::new("conformance");
    let cases = scratch.path().join("conformance");
    common::copy_tree(&common::conformance(), &cases);
    let t = trycmd::TestCases::new();
    t.default_bin_name("adm")
        .env("ADM_CACHE_DIR", scratch.path().join("cache").to_string_lossy().into_owned())
        .case(cases.join("*/*.toml"))
        .case(cases.join("*/*.md"));
    t.run();
    if std::env::var_os("TRYCMD").is_some_and(|m| m == "overwrite") {
        common::copy_back(&cases, &common::conformance());
    }
}
