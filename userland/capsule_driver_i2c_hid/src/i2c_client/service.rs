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

//! The I2C controller driver looked up by its service name, a bounded number
//! of times.

use nonos_libc::{mk_idle_ms, slice::service::service_lookup_into};

// The kernel registers driver.i2c_pci0 when it spawns the controller driver,
// which it does before this one, and drops it when that driver exits (no
// controller, or a controller that never came up). A single lookup can still
// race a spawn that has not finished, so it is retried inside a short window,
// a pause apart. The pauses are real sleeps: retrying with yields ran flat out
// on an idle machine and gave no slow registration any more time. Past the
// window the controller driver is gone, and so is the bus.
const LOOKUP_ATTEMPTS: u32 = 100;
const LOOKUP_PAUSE_MS: u64 = 20;

pub fn resolve() -> Option<(u32, u32)> {
    lookup_within(LOOKUP_ATTEMPTS, lookup_once, || {
        let _ = mk_idle_ms(LOOKUP_PAUSE_MS);
    })
}

fn lookup_once() -> Option<(u32, u32)> {
    let name = b"driver.i2c_pci0";
    let mut port = 0u32;
    let mut pid = 0u32;
    let r = service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid));
    (r >= 0 && port != 0 && pid != 0).then_some((port, pid))
}

/// Up to `attempts` lookups, with a `pause` between two of them and none
/// after the last, so the wait is bounded by the attempts and the pauses.
fn lookup_within<T>(
    attempts: u32,
    mut lookup: impl FnMut() -> Option<T>,
    mut pause: impl FnMut(),
) -> Option<T> {
    for attempt in 0..attempts {
        if attempt > 0 {
            pause();
        }
        if let Some(found) = lookup() {
            return Some(found);
        }
    }
    None
}
