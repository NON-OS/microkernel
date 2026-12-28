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

//! The target MkCapsuleVerify holds a manifest to
//! (src/syscall/microkernel/capsule_verify/target.rs, as it ships): the
//! kernel's own, or for the Linux personality, which hosts guests, the Linux
//! target of the kernel's architecture that every Linux program is signed
//! for. Held to the kernel's target, the personality's proof of perl, of
//! python3 and of every Linux program came back EACCES.

#[path = "../../../src/syscall/microkernel/capsule_verify/target.rs"]
mod target;

use target::{admitted, linux_of};

const KERNEL: &str = "x86_64-nonos-user";
const LINUX: &str = "x86_64-unknown-linux-musl";
/// What userland/linux_userland/Userland.mk signs every Linux program for.
const USERLAND_MK: &str = include_str!("../../linux_userland/Userland.mk");

#[test]
fn the_personality_proves_a_linux_program_for_its_linux_target() {
    assert_eq!(admitted(LINUX, KERNEL, true), LINUX);
}

#[test]
fn a_caller_that_hosts_no_guest_is_held_to_the_kernel_target() {
    assert_eq!(admitted(LINUX, KERNEL, false), KERNEL);
    assert_eq!(admitted(KERNEL, KERNEL, false), KERNEL);
}

#[test]
fn any_other_target_is_held_to_the_kernel_target_whoever_asks() {
    assert_eq!(admitted(KERNEL, KERNEL, true), KERNEL);
    assert_eq!(admitted("aarch64-unknown-linux-musl", KERNEL, true), KERNEL);
    assert_eq!(admitted("x86_64-unknown-linux-gnu", KERNEL, true), KERNEL);
    assert_eq!(admitted(LINUX, "unknown-target", true), "unknown-target");
}

#[test]
fn each_architecture_has_its_own_linux_target() {
    assert_eq!(linux_of(KERNEL), Some(LINUX));
    assert_eq!(linux_of("aarch64-nonos-user"), Some("aarch64-unknown-linux-musl"));
    assert_eq!(linux_of("x86_64-unknown-linux-musl"), None);
}

#[test]
fn every_linux_program_is_signed_for_the_target_the_personality_proves() {
    let line =
        USERLAND_MK.lines().find(|l| l.starts_with("CAPSULE_TARGET")).expect("CAPSULE_TARGET");
    assert_eq!(line.split(":=").nth(1).map(str::trim), linux_of(KERNEL));
}
