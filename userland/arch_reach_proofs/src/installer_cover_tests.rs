// NONOS Operating System (AGPL-3.0-or-later)
//! capsule_nonos_install keeps its arch-reach row while it serves a path
//! capsule_install does not: before anything is written, each capsule of the
//! install set is checked with MkCapsuleVerify (its step_prove, in
//! proveset_one.S). capsule_install shows what the kernel checked at spawn and
//! copies the signed programs the stick carries, but calls no MkCapsuleVerify
//! itself. Once it does, this test fails and the older installer, its row,
//! its spawn entry and its build line can go (docs/architecture/developer-builds.md).

use std::path::Path;

/// Every file under `dir` whose name ends in one of `ends`, read whole.
fn sources(dir: &Path, ends: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let p = entry.path();
        if p.is_dir() {
            out.extend(sources(&p, ends));
        } else if ends.iter().any(|e| p.to_string_lossy().ends_with(e)) {
            out.push(std::fs::read_to_string(&p).unwrap());
        }
    }
    out
}

#[test]
fn the_older_installer_verifies_each_capsule_and_the_shipping_one_does_not_yet() {
    let old = sources(Path::new("../capsule_nonos_install/src"), &[".S"]);
    assert!(
        old.iter().any(|s| s.contains("SYS_CAPSULE_VERIFY")),
        "capsule_nonos_install no longer checks each capsule: its row can go"
    );
    let new = sources(Path::new("../capsule_install/src"), &[".rs"]);
    assert!(
        !new.iter().any(|s| s.contains("mk_capsule_verify") || s.contains("N_MK_CAPSULE_VERIFY")),
        "capsule_install now checks each capsule before writing: retire capsule_nonos_install \
         (its arch-reach row, spawn_plan/apps.rs, mk/20-build.mk and the docs), one commit each"
    );
}
