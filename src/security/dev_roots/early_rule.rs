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

//! The gate of an enrol on the restore of the kept roots: op 14 opens it
//! once a boot, and ASK_ENROL waits for it. The one record of an enrol
//! asked before is written the first time a boot refuses one, and never
//! again that boot, so a store that asks in a loop fills nothing.

use core::sync::atomic::{AtomicBool, Ordering};

/// Set by the one restore of this boot: a later one could bring back a
/// root the person removed since.
static RESTORED: AtomicBool = AtomicBool::new(false);

/// Whether op 14 was called this boot, which ASK_ENROL waits for.
pub fn restored() -> bool {
    RESTORED.load(Ordering::SeqCst)
}

/// Mark the boot restored: true for the first call of the boot alone.
pub fn first_restore() -> bool {
    !RESTORED.swap(true, Ordering::SeqCst)
}

/// What the person reads in the audit log.
pub const EARLY: &str = "release enrolment asked before the kept roots were restored; refused";

/// Call `record` the first time `noted` is found unset, and set it.
pub fn record_once(noted: &AtomicBool, record: impl FnOnce(&'static str)) {
    if !noted.swap(true, Ordering::SeqCst) {
        record(EARLY);
    }
}
