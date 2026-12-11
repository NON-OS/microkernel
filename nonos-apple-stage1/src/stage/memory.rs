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

//! The stage memory, caching on: the identity map over RAM, and the arena
//! the kernel checks allocate from, clear of everything the stage still
//! reads or draws on.

use core::ptr::{addr_of, addr_of_mut};

use super::boot::Booted;
use super::report::{show, status, stop};
use super::stop::Stop;
use crate::boot_args;
use crate::carry::Carried;
use crate::mmu::{self, ENTRIES, SLOTS};
use crate::{allocator, cpu, heap};

/// The tables of the identity map, page aligned as a table base must be.
#[repr(C, align(4096))]
struct Tables {
    l0: [u64; ENTRIES],
    l1: [[u64; ENTRIES]; SLOTS],
}
static mut TABLES: Tables = Tables { l0: [0; ENTRIES], l1: [[0; ENTRIES]; SLOTS] };

/// The arena size: many times what the kernel checks were seen to need.
const ARENA: u64 = 64 << 20;

/// The framebuffer iBoot left lit: its base and length.
pub(super) fn framebuffer(b: &Booted) -> (u64, u64) {
    (b.args.video.base, b.args.video.stride.saturating_mul(b.args.video.height))
}

/// Map one to one and turn caching on: Normal only whole gigabytes of the
/// RAM the boot arguments give; the rest, iBoot carve-outs that speculation
/// must not reach (aura#284), Device. Stops when the map cannot say it.
pub(super) fn cache_on(b: &mut Booted, base: u64, args_at: u64) {
    // Built with the MMU off, so the tables are in memory; every range read
    // from now on is invalidated, so no line left by iBoot is hit.
    // SAFETY: only the booting core touches the tables, before they are live.
    let tables = unsafe { &mut *addr_of_mut!(TABLES) };
    let l1_base = addr_of!(tables.l1) as u64;
    let ram = b.args.phys_base;
    let normal = ((ram + b.args.mem_size) & !(mmu::GIB - 1)).max(ram + mmu::GIB);
    let at = |i: usize| l1_base + (i * ENTRIES * 8) as u64;
    let built = mmu::build(ram, normal.saturating_sub(ram), &mut tables.l0, &mut tables.l1, at);
    if built.is_err() {
        stop(&mut b.con, Stop::BadMap);
    }
    cpu::invalidate(base, b.kept_end);
    cpu::invalidate(args_at, args_at + boot_args::HEADER_LEN as u64);
    cpu::invalidate(b.args.devtree, b.args.devtree + b.args.devtree_size);
    if let Some(c) = &mut b.con {
        c.write(b"caching on, Normal to ");
        c.hex(normal);
        c.write(b"\n");
    }
    // SAFETY: the tables map one to one the RAM holding the stage, its stack,
    // its kernel, the arguments and the tree, each range just invalidated.
    unsafe {
        cpu::on(addr_of!(tables.l0) as u64, mmu::tcr(cpu::e2h(), cpu::pa_range()), mmu::MAIR)
    };
    status(3);
    if let Some(c) = &mut b.con {
        c.write(b"MMU on\n");
    }
    show(&b.con);
}

/// Place the arena and hand it to the allocator; its base and length.
pub(super) fn arena(b: &mut Booted, base: u64, args_at: u64) -> (u64, u64) {
    // The arena the kernel checks allocate from, above what iBoot placed
    // and clear of everything the stage still reads or draws on.
    let fb = framebuffer(b);
    let avoid = [
        (base, b.kept_end - base),
        (args_at, boot_args::HEADER_LEN as u64),
        (b.args.devtree, b.args.devtree_size),
        fb,
    ];
    let ram_end = b.args.phys_base.saturating_add(b.args.mem_size);
    // Room for the checks' work and for the stage copy of the image,
    // which is the only copy checked and loaded (`copy_in`).
    let carried_len = match b.carried {
        Carried::Image { len, .. } => len,
        Carried::Nothing => 0,
    };
    let Some(arena_len) = carried_len.checked_add(0x3FFF).map(|l| ARENA + (l & !0x3FFF)) else {
        stop(&mut b.con, Stop::NoArena)
    };
    let Some(arena) =
        heap::place(b.args.top_of_kernel_data, arena_len, b.args.phys_base, ram_end, &avoid)
    else {
        stop(&mut b.con, Stop::NoArena)
    };
    cpu::invalidate(arena, arena + arena_len);
    // SAFETY: placed inside the RAM the boot arguments give the payload,
    // clear of the stage, its arguments, the tree and the framebuffer, and
    // mapped Normal; invalidated so no line iBoot left is hit; nothing has
    // been allocated before.
    unsafe { allocator::init(arena, arena_len) };
    if let Some(c) = &mut b.con {
        c.write(b"arena at ");
        c.hex(arena);
        c.write(b", ");
        c.dec(arena_len >> 20);
        c.write(b" MiB\n");
    }
    #[cfg(feature = "semihosting")]
    crate::semihosting::dump(b"stage1-arena.bin\0", &arena.to_le_bytes());
    (arena, arena_len)
}
