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

//! The broker kill of the ADR 0004 stage lane (Capsule.mk): once the other
//! stage tests are done, kill the installer while the kernel stages a load
//! for this capsule, and say so. What the kill must come to is in the lines
//! of the kernel, which the lane reads: `[STAGE] orphan pid=` of the
//! installer after the note, then an idle line with every entry and frame
//! given back (nonos-ci/attack_suite/stage_lines.py).

#![no_std]
#![no_main]

mod appear;
mod line;
mod procs;
mod reap;
mod wait;
mod wire;

/// # Safety
/// The kernel enters here once, on a fresh stack.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    reap::run();
    nonos_libc::mk_exit(0)
}
