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
//! record alone. Nothing here probes a disk or waits for one.

use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use nonos_toolchain_bundle::{parse_list, Placed, LIST_LEN};
use spin::Once;

use super::list_rule::{decide, Outcome, PAGE};
use super::records::records;
use crate::hardware::block_device::{chosen, read_kept, tools};

const _: () = assert!(PAGE == LIST_LEN as u64);

static LISTED: Once<Vec<Placed>> = Once::new();
static TOLD: AtomicBool = AtomicBool::new(false);

/// Why the list cannot be answered now: no disk kept yet, or a read failed.
/// Neither is held, so a later call asks again.
pub(super) struct NotYet;

/// The bundles of this boot.
pub(super) fn listed() -> Result<&'static [Placed], NotYet> {
    if let Some(held) = LISTED.get() {
        return Ok(held);
    }
    let records = records();
    let extent = tools().map(|e| (e.first, e.sectors));
    let read = |lba| {
        let mut page = vec![0u8; LIST_LEN];
        read_kept(lba, &mut page).ok().map(|()| page)
    };
    let parse = |page: Vec<u8>, len| parse_list(&page, len, records);
    let found = match decide(records.len(), chosen().is_some(), extent, read, parse) {
        Outcome::Bundles(found) => found,
        Outcome::NoRecords | Outcome::NoTools => Vec::new(),
        Outcome::Short => refused(&"a partition shorter than its list"),
        Outcome::Refused(e) => refused(&e),
        Outcome::NotYet => return Err(NotYet),
    };
    Ok(LISTED.call_once(|| found))
}

/// No bundle, said once on the serial line and the log.
fn refused(why: &dyn core::fmt::Debug) -> Vec<Placed> {
    if !TOLD.swap(true, Ordering::Relaxed) {
        let line = alloc::format!("[TOOLS] tools list refused: {why:?}; no toolchain served");
        crate::sys::serial::println(line.as_bytes());
        crate::log::warn!("{}", line);
    }
    Vec::new()
}
