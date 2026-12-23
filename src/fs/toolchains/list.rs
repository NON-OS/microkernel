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

//! The bundles the tools partition lists (adr/0024), read once from the
//! kept disk on first use and held for the boot (list_rule.rs says which
//! answers are held): each placed by the list and sized by its baked
//! record alone. With no disk kept yet it asks for the boot disk
//! (keep.rs), and reads the tools partition only after that ask.

use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::AtomicBool;

use nonos_toolchain_bundle::{parse_list, Placed, LIST_LEN};
use spin::Once;

use super::keep::keep_disk;
use super::list_rule::{decide, Outcome, PAGE};
use super::records::records;
use super::say::say;
use super::told::{listed as listed_line, not_yet, NO_TOOLS};
use crate::hardware::block_device::{chosen, read_kept, tools};

const _: () = assert!(PAGE == LIST_LEN as u64);

static LISTED: Once<Vec<Placed>> = Once::new();
/// The list held for the boot: placed, refused or no partition; said once.
static TOLD: AtomicBool = AtomicBool::new(false);
/// The list not read yet, for want of a kept disk or of its page.
static TOLD_WAIT: AtomicBool = AtomicBool::new(false);
static TOLD_READ: AtomicBool = AtomicBool::new(false);

/// Why the list cannot be answered now: no disk kept yet, or a read failed.
/// Neither is held, so a later call asks again.
pub(super) struct NotYet;

/// The bundles of this boot.
pub(super) fn listed() -> Result<&'static [Placed], NotYet> {
    if let Some(held) = LISTED.get() {
        return Ok(held);
    }
    let records = records();
    let read = |lba| {
        let mut page = vec![0u8; LIST_LEN];
        read_kept(lba, &mut page).ok().map(|()| page)
    };
    let parse = |page: Vec<u8>, len| parse_list(&page, len, records);
    // Asked after keep_disk: before it the extent of a disk kept by this
    // very call is not there, and the list would be held empty.
    let extent = || tools().map(|e| (e.first, e.sectors));
    let found = match decide(records.len(), keep_disk, extent, read, parse) {
        Outcome::Bundles(found) => {
            say(&TOLD, &listed_line(tools().map_or(0, |e| e.first), found.len()));
            found
        }
        Outcome::NoRecords => Vec::new(),
        Outcome::NoTools => {
            say(&TOLD, NO_TOOLS);
            Vec::new()
        }
        Outcome::Short => refused(&"a partition shorter than its list"),
        Outcome::Refused(e) => refused(&e),
        Outcome::NotYet => {
            let kept = chosen().is_some();
            say(if kept { &TOLD_READ } else { &TOLD_WAIT }, not_yet(kept));
            return Err(NotYet);
        }
    };
    Ok(LISTED.call_once(|| found))
}

/// No bundle, said once on the serial line and the log.
fn refused(why: &dyn core::fmt::Debug) -> Vec<Placed> {
    say(&TOLD, &alloc::format!("[TOOLS] tools list refused: {why:?}; no toolchain served"));
    Vec::new()
}
