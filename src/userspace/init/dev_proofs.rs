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

//! The development proofs init spawns once at boot, each when its feature is
//! on: spawn_proof (processes, files and sockets through std), go_proof
//! (the Go port) and go_tests (the Go standard library's tests).

#[cfg(feature = "nonos-capsule-spawn-proof")]
pub(super) fn run_spawn_proof() {
    match crate::userspace::capsule_spawn_proof::spawn_spawn_proof_capsule() {
        Ok(()) => crate::sys::boot_log::ok("SPAWN-PROOF", "capsule spawned"),
        Err(_) => crate::sys::boot_log::error("SPAWN-PROOF capsule spawn failed"),
    }
}

#[cfg(not(feature = "nonos-capsule-spawn-proof"))]
pub(super) fn run_spawn_proof() {}

#[cfg(feature = "nonos-capsule-go-proof")]
pub(super) fn run_go_proof() {
    match crate::userspace::capsule_go_proof::spawn_go_proof_capsule() {
        Ok(()) => crate::sys::boot_log::ok("GO-PROOF", "capsule spawned"),
        Err(_) => crate::sys::boot_log::error("GO-PROOF capsule spawn failed"),
    }
}

#[cfg(not(feature = "nonos-capsule-go-proof"))]
pub(super) fn run_go_proof() {}

#[cfg(feature = "nonos-capsule-go-tests")]
pub(super) fn run_go_tests() {
    match crate::userspace::capsule_go_tests::spawn_go_tests_capsule() {
        Ok(()) => crate::sys::boot_log::ok("GO-TESTS", "capsule spawned"),
        Err(_) => crate::sys::boot_log::error("GO-TESTS capsule spawn failed"),
    }
}

#[cfg(not(feature = "nonos-capsule-go-tests"))]
pub(super) fn run_go_tests() {}
