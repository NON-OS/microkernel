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
//! Whether driver.xhci0 left the last call that could tell unanswered
//! (heard_rule.rs). A stick let go while the host gave no reply is the
//! controller's doing and comes back at once (scan/ports.rs `host_failed`),
//! and never counts toward the rest a failing stick's port takes.

use core::sync::atomic::{AtomicBool, Ordering};

use super::heard_rule::after;

static UNANSWERED: AtomicBool = AtomicBool::new(false);

/// A call that waited `waited` ms got a reply (`answered`), or none.
pub fn heard(answered: bool, waited: u64) {
    let before = UNANSWERED.load(Ordering::Relaxed);
    UNANSWERED.store(after(before, answered, waited), Ordering::Relaxed);
}

/// Whether the host gave no reply to the last call that could tell.
pub fn unanswered() -> bool {
    UNANSWERED.load(Ordering::Relaxed)
}
