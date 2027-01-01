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

//! The run of the stage, step by step: boot, caching on, the arena, the kernel
//! admitted on the copy of the stage, the tree of the kernel, the kernel placed
//! and its handoff written, caching off, and the entry.

use core::ptr::addr_of;

use super::admit::admit;
use super::hand_over::{hand_over, Handing};
use super::image::{copy_blocks, copy_in, load};
use super::report::{show, status, stop};
use super::stop::Stop;
use super::{boot, memory, tree};
use crate::admitted::Admitted;
use crate::boot_args;
use crate::carry::Carried;
use crate::cpu;
use crate::kernel_tree::Plan;
use crate::normal_ram::Ram;
use crate::STAGE1_SPIN;

pub fn run(args_at: u64, base: u64) -> ! {
    let mut b = boot::boot(args_at, base);
    memory::cache_on(&mut b, base, args_at);
    let (arena, arena_len) = memory::arena(&mut b, base, args_at);
    let measured = super::measure::measure(base);
    super::evidence::say(&mut b.con, measured, &b.evidence);
    let (end, fb) = (b.end, memory::framebuffer(&b));
    let (ram_base, ram_end) = Ram::of(&b.m, &b.args).placeable().unwrap_or_default();
    // A refusal stops inside `admit`; coming back means admitted. What is
    // admitted is the copy of the stage, never the bytes iBoot loaded, so
    // nothing can change between the check and the load.
    let admitted = match b.carried {
        Carried::Image { at, len } => {
            super::evidence::say_firmware(&mut b.con, &b.firmware);
            let copy = copy_in(&mut b.con, at, len);
            let (e, f) = (&mut b.evidence, &mut b.firmware);
            let blocks = [&mut e.trailer, &mut e.record, &mut f.manifest, &mut f.trackpad];
            copy_blocks(&mut b.con, blocks);
            #[cfg(feature = "semihosting")]
            // SAFETY: `find` bounded the carried image inside what iBoot
            // loaded, mapped Normal, and nothing reads it after `copy_in`.
            unsafe {
                super::image::scribble(at, len)
            };
            Some(admit(&mut b.con, copy))
        }
        Carried::Nothing => None,
    };
    let cuts = super::ctxr::cuts().unwrap_or([0; 12]);
    let seed = super::tree::seed(&b.adt);
    let spin_table = addr_of!(STAGE1_SPIN) as u64;
    let plan = Plan { reserved: (base, end - base), spin_table, cuts, seed };
    tree::write(&mut b.con, &b.m, &plan);
    let entry = admitted.map(|kernel: Admitted| {
        // Only the stage: what it carried is read from the arena now, so
        // the kernel may lie over the original and the execute window needs
        // room for one of the two, not both.
        let avoid = [
            (base, end - base),
            (args_at, boot_args::HEADER_LEN as u64),
            (b.args.devtree, b.args.devtree_size),
            fb,
            (arena, arena_len),
        ];
        let entry = load(
            &mut b.con,
            kernel.kernel(),
            b.args.top_of_kernel_data,
            ram_base,
            ram_end,
            &avoid,
            (cuts[11] > cuts[10]).then_some((cuts[10], cuts[11])),
        );
        let h = Handing {
            args: &b.args,
            adt: &b.adt,
            m: &b.m,
            stage: (base, end),
            args_at,
            kernel: &kernel,
            entry,
            evidence: &b.evidence,
            firmware: &b.firmware,
            measured,
        };
        (entry, hand_over(&mut b.con, &h))
    });
    // Caching off again before anything that runs with the MMU off reads
    // what was written: the tree, the data of the stage, the screen, and the
    // kernel (cleaned in `load`).
    cpu::clean(base, end);
    show(&b.con);
    // SAFETY: everything written with caching on was cleaned just above.
    unsafe { cpu::off() };
    status(4);
    let Some((entry, handoff)) = entry else { stop(&mut b.con, Stop::NoKernel) };
    status(Stop::KernelEntering as u64);
    // SAFETY: the MMU and caches are off; the image of the kernel, its tree and
    // the spin table its secondaries wait on were cleaned to the point of
    // coherency with the MMU on; `entry` is inside the image `load` placed
    // and wrote, the tree is the one written above, and the handoff and its
    // map are in the image of the stage, cleaned with it.
    unsafe { cpu::enter(entry, tree::at(), handoff) }
}
