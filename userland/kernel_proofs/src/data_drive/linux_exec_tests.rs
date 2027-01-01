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

//! capsule_linux exec and interpreter paths on a /pkg program: asked of
//! the kernel MkDriveProof before any trailer, admitted holding nothing,
//! and a policy is never run as a program. Both paths go through
//! attest::verify (exec_resolve.rs, interp_ld.rs).

const ATTEST: &str = include_str!("../../../capsule_linux/src/linux/attest.rs");
const DRIVE: &str = include_str!("../../../capsule_linux/src/linux/attest_drive.rs");
const EXEC: &str = include_str!("../../../capsule_linux/src/linux/call/spawn/exec_resolve.rs");
const INTERP: &str = include_str!("../../../capsule_linux/src/linux/image/interp_ld.rs");

#[test]
fn a_pkg_program_is_asked_of_the_kernel_before_any_trailer() {
    let pkg = ATTEST.find("if crate::linux::file::is_pkg(path) {\n        return attest_drive::verify(path, image);").expect("the drive path");
    let trailer = ATTEST.find("fetch(path, b\".zk_trailer.bin\")").expect("the trailer path");
    assert!(pkg < trailer);
    assert!(EXEC.contains("crate::linux::attest::verify(&path, &bytes)"));
    assert!(INTERP.contains("crate::linux::attest::verify(&at, &raw)"));
}

#[test]
fn a_drive_program_holds_nothing_and_a_policy_is_not_one() {
    let policy = DRIVE.find("if in_a_domain(image) {").expect("the policy refusal");
    let proof =
        DRIVE.find("mk_drive_proof(on_drive, image, &mut out) != 0").expect("the kernel's proof");
    let ok = DRIVE.find("Ok(CapsuleVerifySummary::zeroed())").expect("caps 0");
    assert!(policy < proof && proof < ok);
    assert!(DRIVE.contains("path.strip_prefix(b\"/pkg/\")"));
}

const LOAD: &str = include_str!("../../../capsule_linux/src/linux/call/spawn/exec_load.rs");

/// What is proved is what is mapped: one immutable local buffer from the
/// read to the map, never the memory of a guest, never shared, never re-read.
#[test]
fn the_proved_bytes_are_the_mapped_bytes() {
    let read = EXEC.find("let bytes = match program(&path) {").expect("one read");
    let proof = EXEC.find("crate::linux::attest::verify(&path, &bytes)").expect("the proof");
    let kept = EXEC
        .find("return Ok(Program { path, bytes, argv: args, app });")
        .expect("the same bytes kept");
    assert!(read < proof && proof < kept);
    assert!(
        !EXEC.contains("let mut bytes") && !EXEC.contains("&mut bytes"),
        "the proved bytes are written"
    );
    assert_eq!(EXEC.matches("match program(").count(), 1, "the program is read twice");
    assert!(
        LOAD.contains("program: &Program")
            && LOAD.contains("image::program(guest, &program.bytes)")
    );
    let raw = INTERP.find("let raw: Vec<u8> = store_read(").expect("the interpreter's read");
    let checked = INTERP.find("crate::linux::attest::verify(&at, &raw)").expect("its proof");
    let mapped = INTERP.find("load_at(guest, &raw, INTERP_BASE)").expect("its map");
    assert!(raw < checked && checked < mapped);
    assert!(!INTERP.contains("&mut raw") && !INTERP.contains("let mut raw"));
    assert_eq!(INTERP.matches("store_read(").count(), 1);
}
