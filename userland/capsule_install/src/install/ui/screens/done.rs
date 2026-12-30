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

//! The receipt: the disk, what was written, what was read back, and the
//! identifiers a firmware boot menu will show for it, after an update the
//! ones it already had. A removal makes no identifiers and reads nothing
//! back. Then the one instruction that matters: what to do before Enter.

use alloc::format;
use alloc::string::String;

use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::facts::{capital, fact};
use nonos_brand::screen::ink::Style;
use nonos_brand::screen::lines::flow;
use nonos_brand::screen::theme::{FG, HINT, REFUSED};

use crate::install::format::{bytes, hex_prefix};
use crate::install::state::{Outcome, State};
use crate::install::tpm_owner::Owned;
use crate::install::ui::disk::name_and_size;

/// What was done, what to do now, and what the next start does.
pub type Said = [&'static str; 3];
const UNPLUG: &str = "Remove the USB stick, then press Enter to restart.";
const REMOVED: Said = [
    "NØNOS is removed, and so is the partition table of this disk.",
    "Press Enter to restart.",
    "The disk is ready for another system to be installed on it.",
];
const UPDATED: Said = [
    "NØNOS is updated, and your data volume is as it was.",
    UNPLUG,
    "The computer starts the new NØNOS from its own disk from now on.",
];
/// The first start from the disk: the loader makes its own boot entry once
/// it runs from it (nonos-bootloader boot_entry), and a firmware that does
/// not try a disk without one says no disk can start.
pub const FIRST_START: &str = "If the computer then says no disk can start, open its boot menu at power on and choose this disk once; NØNOS adds its own entry when it starts.";
const INSTALLED: Said = ["NØNOS is on this disk.", UNPLUG, FIRST_START];

pub fn paint(state: &State, cv: &mut Canvas) {
    let Some(o) = state.outcome.as_ref() else { return };
    let l = cv.l;
    let mut y = l.body_y;
    if let Some(d) = state.selected_disk() {
        y = flow(cv, (l.col_x, y), l.col_w, &name_and_size(d), Style::Lead, FG);
    }
    let [done, now, next] = said(state.removing(), state.updating());
    y = flow(cv, (l.col_x, y), l.col_w, done, Style::Body, FG) + l.gap;
    y = if state.removing() {
        fact(cv, y, "cleared", &bytes(o.bytes_written), Style::Hint)
    } else {
        receipt(state, o, cv, y)
    };
    y = flow(cv, (l.col_x, y + l.gap), l.col_w, now, Style::Strong, FG);
    // A refused restart says so here (event/after.rs), never silently.
    let (said, colour) = match state.notice.as_deref() {
        Some(why) => (why, REFUSED),
        None => (next, HINT),
    };
    y = flow(cv, (l.col_x, y), l.col_w, &capital(said), Style::Hint, colour);
    if let Some(owned) = state.owned {
        let (said, colour) = owned_text(owned);
        flow(cv, (l.col_x, y), l.col_w, &said, Style::Hint, colour);
    }
}

/// The three lines of the screen, for a removal, an update or an install.
pub fn said(removing: bool, updating: bool) -> Said {
    match (removing, updating) {
        (true, _) => REMOVED,
        (_, true) => UPDATED,
        _ => INSTALLED,
    }
}

fn receipt(state: &State, o: &Outcome, cv: &mut Canvas, y: u32) -> u32 {
    let mut y = fact(cv, y, "written", &bytes(o.bytes_written), Style::Hint);
    y = fact(cv, y, "read back", &bytes(o.bytes_verified), Style::Hint);
    y = fact(cv, y, "write time", &format!("{} s", o.seconds), Style::Hint);
    y = fact(cv, y, "store", &format!("{} files", o.store_files), Style::Hint);
    y = fact(cv, y, "toolchains", o.toolchains.as_deref().unwrap_or("-"), Style::Hint);
    let measured = hex_prefix(&state.boot.kernel_blake3);
    y = fact(cv, y, "kernel measurement", &measured, Style::Code);
    let guid = |g| core::str::from_utf8(g).unwrap_or("");
    y = fact(cv, y, "disk", guid(&o.disk_guid), Style::Code);
    fact(cv, y, "boot partition", guid(&o.partition_guid), Style::Code)
}

/// What became of the TPM ownership question.
fn owned_text(owned: Owned) -> (String, u32) {
    match owned {
        Owned::Sealed => ("NØNOS owns this computer's TPM.".into(), HINT),
        Owned::Declined => ("The TPM was left as it was.".into(), HINT),
        Owned::Stopped { errno, done } => {
            (format!("The TPM was not taken over ({errno}, steps done {done:#x})."), REFUSED)
        }
    }
}
