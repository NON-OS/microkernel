// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Each check of the table of the checks page (ADR 0004) reads the image and
//! returns a verdict made from it, each caller of the table is changed as it
//! lists, and the two forms over bare bytes are gone.

use super::measured_tests::{only, read, SPAWN};

#[test]
fn every_check_of_the_table_takes_the_image() {
    for (file, takes) in [
        ("security/capsule_attest/verify.rs", "    image: &MeasuredImage<'_>,\n    granted_caps: u64,\n) -> Result<Proved, AttestError> {"),
        ("security/capsule_manifest/verify/publisher.rs", "    payload: &MeasuredImage<'_>,\n"),
        ("security/local_build/sign.rs", "    image: &MeasuredImage<'_>,\n    granted_caps: u64,\n    root: &[u8; 32],\n) -> Option<Admitted> {"),
        ("security/dev_roots/release.rs", "    image: &MeasuredImage<'_>,\n    caps: u64,\n    trailer: &[u8],\n) -> Option<(Admitted, u64)> {"),
        (&format!("{SPAWN}admitted_copies/mod.rs"), "pub(crate) fn find(image: &MeasuredImage<'_>) -> Option<Admission> {"),
        ("security/dev_grants/table.rs", "pub fn granted(image: &MeasuredImage<'_>) -> u64 {"),
    ] {
        assert!(read(file).contains(takes), "{file}");
    }
    // The forms over bare bytes or a bare digest are gone.
    for gone in ["verify_capsule_attestation", "verify_capsule_digest", "fn verify_with_publisher("]
    {
        only(gone, &[]);
    }
}

#[test]
fn each_caller_of_the_table_is_changed_as_listed() {
    for (file, now) in [
        (format!("{SPAWN}runner/preflight.rs"), "attest_gate(spec, required_caps, image)?"),
        (
            format!("{SPAWN}runner/attest_gate.rs"),
            "match verify_measured(trailer, image, install_caps) {",
        ),
        (
            format!("{SPAWN}from_vfs/load/local_child.rs"),
            "let verdict = proved(&image, trailer, requested_caps)?;",
        ),
        (
            format!("{SPAWN}from_vfs/load/local_proof.rs"),
            "local_build::verify(trailer, image, requested_caps, &root)",
        ),
        (
            format!("{SPAWN}from_vfs/load/release_child.rs"),
            "let pinned = release_for(&image, requested_caps, trailer);",
        ),
        (format!("{SPAWN}from_vfs/load/copy_child.rs"), "let found = copies::find(&image);"),
        ("userspace/capsule_install/identity.rs".into(), "*MeasuredImage::of(elf).digest()"),
        (
            "userspace/attest_refusal/attack_line.rs".into(),
            "verify_measured(trailer, &MeasuredImage::of(elf), caps)",
        ),
        (
            "syscall/microkernel/capsule_verify/gate.rs".into(),
            "match verify_measured(trailer, image, manifest.required_caps) {",
        ),
        (
            "syscall/microkernel/capsule_verify/verify.rs".into(),
            "super::gate::check(&manifest, &image, trailer)?;",
        ),
    ] {
        assert!(read(&file).contains(now), "{file}: {now}");
    }
    let verify = read("syscall/microkernel/capsule_verify/verify.rs");
    assert_eq!(verify.matches("MeasuredImage::of(").count(), 1, "MkCapsuleVerify hashes once");
    assert!(verify
        .contains("super::target::admitted(named, env!(\"NONOS_USER_TARGET\"), hosts_guests);"));
    assert!(verify.contains("        &image,\n        // Checked against the target the kernel was built for, as a spawn is,\n        // or for the Linux personality its Linux target (target.rs).\n        target,"));
}

/// A manifest's target triple is checked against the target the kernel was
/// built for. Handing the check the manifest's own triple as the one it must
/// equal made it pass for every manifest.
#[test]
fn the_target_triple_is_checked_against_the_kernel_target() {
    only("target_triple: manifest.target_triple_str()", &[]);
    only("        manifest.target_triple_str(),\n", &[]);
    for file in [
        format!("{SPAWN}from_vfs/load/spawn.rs"),
        format!("{SPAWN}from_vfs/load/staged.rs"),
        format!("{SPAWN}from_vfs/load/child.rs"),
    ] {
        assert!(read(&file).contains("target_triple: env!(\"NONOS_USER_TARGET\"),"), "{file}");
    }
}
