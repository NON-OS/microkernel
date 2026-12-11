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

//! A local start the ELF loader cannot map is told apart from one the kernel
//! does not admit: ENOEXEC, not EACCES, so `nonos dev run` does not send the
//! person to rebuild a tag that was never the cause.

use super::{at, body};
use crate::syscall::microkernel::errnos::ERRNO_ACCES;

const ERRNO: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/errno.rs");

#[test]
fn enoexec_is_the_linux_value_and_not_eacces() {
    assert!(ERRNO.contains("pub(super) const ERRNO_NOEXEC: i64 = -8;"));
    assert_ne!(-8, ERRNO_ACCES);
}

#[test]
fn an_image_the_loader_refuses_is_enoexec_and_a_refused_tag_stays_eacces() {
    let map = body(ERRNO, "pub(super) fn errno(");
    let elf = at(map, "LoadError::Spawn(SpawnError::ElfLoad) => ERRNO_NOEXEC,");
    let rest = at(map, "| LoadError::Spawn(_) => ERRNO_ACCES,");
    assert!(elf < rest, "the ElfLoad arm comes before the arm that takes every other spawn error");
    let tag = at(map, "| LoadError::NotLocalBuild");
    assert!(tag < rest, "a tag that is not this machine's is still a refusal of authority");
}
