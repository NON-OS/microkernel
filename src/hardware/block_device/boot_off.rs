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

//! Why the boot disk can never be found this boot, said once each.

use core::sync::atomic::{AtomicU8, Ordering};

use super::boot_groups::Group;
use super::end_slot::Ended;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Why {
    /// A driver it may lie behind ended and is never started again.
    DriverEnded,
    /// The disk the loader came from holds neither the store nor the plan.
    NoPlaces,
    /// A controller it may have been on has left.
    Departed,
}

static TOLD: AtomicU8 = AtomicU8::new(0);

/// Says `why` once a boot, naming the driver of `g`, and gives it back.
pub(super) fn told(why: Why, g: &Group, end: Option<Ended>) -> Why {
    let bit = match why {
        Why::DriverEnded => 1,
        Why::NoPlaces => 2,
        Why::Departed => 4,
    };
    if TOLD.fetch_or(bit, Ordering::AcqRel) & bit != 0 {
        return why;
    }
    let name = g.name;
    let line = match (why, end) {
        (Why::DriverEnded, Some(e)) => alloc::format!(
            "[BLOCK] {name} (pid {}, start {}) ended ({:?}) and is not started again; \
             the boot disk may lie behind it, so no disk is kept this boot",
            e.pid,
            e.generation,
            e.end
        ),
        (Why::DriverEnded, None) => alloc::format!(
            "[BLOCK] {name} ended and is not started again; no disk is kept this boot"
        ),
        (Why::NoPlaces, _) => alloc::format!(
            "[BLOCK] the disk behind {name} holds the partition the loader came from but \
             neither the store nor the disk plan; no disk is kept this boot"
        ),
        (Why::Departed, _) => alloc::format!(
            "[BLOCK] a controller {name} served has left; the boot disk may have been on it, \
             so no disk is kept this boot"
        ),
    };
    crate::sys::serial::println(line.as_bytes());
    why
}
