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
//! the console so the photograph of the first boot records them: the panel
//! framebuffer as iBoot left it, and whether iBoot left an entropy seed in
//! `/chosen` (`random-seed`, as it does for XNU). The length of Only the seed is
//! shown, never its bytes.

use crate::adt::Adt;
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
}
