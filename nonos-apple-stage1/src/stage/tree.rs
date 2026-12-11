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

//! The device tree of the kernel: its buffers, on the boundary the arm64 boot
//! protocol asks, and writing it from the machine the ADT describes.

use core::ptr::{addr_of, addr_of_mut, write_volatile};

use super::report::{show, stop};
use super::stop::Stop;
use crate::adt::Adt;
use crate::fbcon::Console;
use crate::kernel_tree::{self, Plan};
use crate::machine::Machine;

const FDT_LEN: usize = 64 * 1024;
const SEED_CONTEXT: &str = "NONOS apple stage1 2026-12 kernel tree rng-seed";
/// The tree of the kernel, on the 8-byte boundary the arm64 boot protocol asks
/// of the tree passed in x0.
#[repr(C, align(8))]
struct Tree([u8; FDT_LEN]);
static mut FDT: Tree = Tree([0; FDT_LEN]);
static mut FDT_STRINGS: [u8; 4096] = [0; 4096];
/// The length of the tree of the kernel once written.
#[no_mangle]
static mut STAGE1_FDT_LEN: u64 = 0;

/// The address of the tree, for x0 at the entry of the kernel.
pub(super) fn at() -> u64 {
    addr_of!(FDT) as u64
}

/// Write the tree of the kernel; its length. Stops when it does not fit.
pub(super) fn write(con: &mut Option<Console>, m: &Machine, plan: &Plan) -> usize {
    // SAFETY: only the booting core touches the buffers of the tree.
    let written = unsafe {
        kernel_tree::write(m, plan, &mut (*addr_of_mut!(FDT)).0, &mut *addr_of_mut!(FDT_STRINGS))
    };
    let Ok(len) = written else { stop(con, Stop::TreeTooLarge) };
    if let Some(c) = con {
        c.write(b"kernel device tree written, ");
        c.dec(len as u64);
        c.write(b" bytes\n");
    }
    show(con);
    // SAFETY: as above.
    unsafe { write_volatile(addr_of_mut!(STAGE1_FDT_LEN), len as u64) };
    #[cfg(feature = "semihosting")]
    // SAFETY: the tree was just written and nothing else touches it.
    crate::semihosting::dump(b"stage1-kernel.dtb\0", unsafe { &(&*addr_of!(FDT)).0[..len] });
    len
}

/// The kernel `/chosen` `rng-seed`, derived from the `random-seed` iBoot
/// leaves under a context of its own, so it stays independent of the
/// handoff seed taken from the same bytes; all zero when there is none.
pub(super) fn seed(adt: &Adt) -> [u8; 32] {
    let iboot = adt.path("/chosen").and_then(|n| n.prop("random-seed"));
    iboot.filter(|s| s.len() >= 32).map_or([0; 32], |s| blake3::derive_key(SEED_CONTEXT, s))
}
