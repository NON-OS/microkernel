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

//! The disk the toolchain list reads, kept by the list itself when nothing
//! has kept one. MkStoreRead answers from the loader copy without keeping
//! a disk (store_read.rs), so a boot that writes no store kept none, and
//! the list waited for one for the whole boot. The list asks for the boot
//! disk alone (block_device boot_pass.rs), one pass at a time, spaced and
//! bounded (keep_asks.rs, keep_rule.rs).

use core::sync::atomic::AtomicBool;

use super::keep_asks::{Asked, Asks};
use super::keep_rule::TRIES;
use super::say::say;
use super::told::spent;
use crate::hardware::block_device::{boot_disk, chosen, disk_caller_admitted};
use crate::sys::timer::uptime_ms;

static ASKS: Asks = Asks::new();
/// The last pass of the boot kept nothing; said once.
static TOLD_SPENT: AtomicBool = AtomicBool::new(false);

/// Whether a disk is kept, after at most one pass of this call.
pub(super) fn keep_disk() -> bool {
    if chosen().is_some() {
        return true;
    }
    // Every row refuses a caller the disk gate refuses: no pass for it.
    if !crate::process::current_pid().is_some_and(disk_caller_admitted) {
        return false;
    }
    match ASKS.ask(uptime_ms(), || boot_disk().is_some()) {
        Asked::Kept => true,
        Asked::Spent => {
            say(&TOLD_SPENT, &spent(TRIES));
            chosen().is_some()
        }
        Asked::Missed | Asked::Held => chosen().is_some(),
    }
}
