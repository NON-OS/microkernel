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

//! Two facts about the machine the handoff of the kernel will depend on, said on
//! the console so the panel of the first boot records them: the panel
//! framebuffer as iBoot left it, and whether iBoot left an entropy seed in
//! `/chosen` (`random-seed`, as it does for XNU). The length of Only the seed is
//! shown, never its bytes.

use crate::adt::{Adt, AdtError};
use crate::adt_dart::{DartError, Darts};
use crate::boot_args::BootArgs;
use crate::fbcon::Console;

pub fn say(c: &mut Console<'_>, args: &BootArgs, adt: &Adt<'_>) {
    let v = &args.video;
    c.write(b"panel ");
    c.dec(v.width);
    c.write(b"x");
    c.dec(v.height);
    c.write(b", depth ");
    c.dec(v.depth & 0xff);
    c.write(b", stride ");
    c.dec(v.stride);
    c.write(b" bytes\n");
    match adt.path("/chosen").and_then(|n| n.prop("random-seed")) {
        Some(seed) => {
            c.write(b"random-seed ");
            c.dec(seed.len() as u64);
            c.write(b" bytes\n");
        }
        None => c.write(b"no random-seed in /chosen\n"),
    }
    crate::survey_usb::say(c, adt);
}

/// The DARTs the kernel tree will name, or why none: with no DART the kernel
/// confines no device DMA and stops, so the line that says which belongs here.
pub fn darts(c: &mut Console<'_>, darts: &Result<Darts, DartError>) {
    match darts {
        Ok(d) => {
            c.write(b"DARTs ");
            c.dec(d.count as u64);
            c.write(b" for the kernel, ");
            c.dec(d.live_mappers() as u64);
            c.write(b" mappers, ");
            c.dec(d.left_out as u64);
            c.write(b" nodes left out\n");
            if let Some(r) = &d.refused {
                c.dec(d.refused_count as u64);
                c.write(b" read wrongly, first ");
                let len = r.name.iter().position(|b| *b == 0).unwrap_or(r.name.len());
                c.write(&r.name[..len]);
                c.write(b": ");
                c.write(rule(r.why));
                for (what, len) in
                    [&b"; reg "[..], b", vm-base ", b", instance "].iter().zip(r.lens)
                {
                    c.write(what);
                    c.dec(len as u64);
                }
                c.write(b" bytes\n");
            }
        }
        Err(e) => {
            c.write(b"DARTs refused: ");
            c.write(rule(*e));
            c.write(b"\n");
        }
    }
}

/// The rule a DART node breaks, in words.
fn rule(e: DartError) -> &'static [u8] {
    match e {
        DartError::Adt(AdtError::Untranslatable) => b"a window outside the ranges of arm-io",
        DartError::Adt(_) => b"a node or reg the ADT reader refuses",
        DartError::TooMany => b"more DARTs or mappers than the stage holds",
        DartError::VmBase => b"a vm-base neither 4 nor 8 bytes",
        DartError::Window => b"a window too small or past the address space",
        DartError::Mapper => b"a mapper without a phandle or past the streams",
        DartError::Instance => b"an instance not 16 bytes a window",
    }
}
