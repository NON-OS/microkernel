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
    let proof = DRIVE.find("mk_drive_proof(on_drive, image, &mut out) != 0").expect("the kernel's proof");
    let ok = DRIVE.find("Ok(CapsuleVerifySummary::zeroed())").expect("caps 0");
    assert!(policy < proof && proof < ok);
    assert!(DRIVE.contains("path.strip_prefix(b\"/pkg/\")"));
}
