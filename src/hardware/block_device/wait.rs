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

//! How long a disk that may be the boot disk has refused, for the one line
//! a boot says when it gives up on it (gave_up.rs). It decides nothing: a
//! walk that meets a refusal keeps nothing, however long it lasts.

use core::sync::atomic::AtomicU64;

use super::wait_since::{over, stamp};
use crate::sys::timer::uptime_ms;

/// How long a refusal lasts before the line is said.
pub(super) const BOOT_WAIT_MS: u64 = 15_000;

/// When a disk was first refused, in uptime milliseconds plus one; 0 before.
static SINCE: AtomicU64 = AtomicU64::new(0);

/// Start the clock at the first refusal. The refusals of a killed caller
/// are its own end, never one of the disk, so they start nothing.
pub(super) fn refused_now() {
    if !caller_gone() {
        stamp(&SINCE, uptime_ms());
    }
}

/// Whether the refusal has lasted `BOOT_WAIT_MS`, without starting it.
pub(super) fn wait_over() -> bool {
    over(&SINCE, uptime_ms(), BOOT_WAIT_MS)
}

/// The caller was killed meanwhile: its asks failed for its own end.
fn caller_gone() -> bool {
    crate::process::current_pid().is_some_and(|p| crate::process::scheduler::selection::is_dead(p))
}
