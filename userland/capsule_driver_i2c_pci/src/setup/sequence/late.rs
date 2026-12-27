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

//! A controller that came up before the firmware declared any device
//! (capsule_acpi had not published its records yet). Once the declarations
//! are no longer empty, it is bound as setup binds one if a declaration
//! names it, and is otherwise given the reach setup's last resort gives;
//! every other controller they name is brought up beside it, as setup
//! brings them up, up to `MAX_BUSES`. The wait ends then, whatever came up.

use alloc::vec::Vec;

use super::bind::bind;
use super::order::{also_named, declared};
use super::others::bring_up_named;
use crate::discover::{find_touchpad_addrs, AcpiTouchpad, Found, MAX_TARGETS};
use crate::driver::Driver;
use crate::server::route::MAX_BUSES;
use crate::transaction::Presence;

/// `buses`, whose first still waits for a declaration, as the declarations
/// now stand among `cands`; true once there were any and the wait ended.
pub fn bind_late(buses: &mut Vec<Driver>, cands: &[Found]) -> bool {
    let mut buf = [AcpiTouchpad::default(); MAX_TARGETS];
    let t = find_touchpad_addrs(&mut buf);
    let targets: &[AcpiTouchpad] = &buf[..t];
    if targets.is_empty() || buses.is_empty() {
        return false;
    }
    let driver = buses.remove(0);
    let dev = cands.iter().find(|d| d.device_id == driver.device_id).copied().unwrap_or_default();
    let mut first = match targets.iter().find(|tg| tg.names(&dev)) {
        Some(tg) => bind(driver, &dev, tg, Presence::Absent, targets),
        None => {
            let mut driver = driver;
            driver.fallback = declared(&dev, targets);
            driver.reach.set(driver.fallback);
            driver
        }
    };
    first.declared_none = false;
    buses.insert(0, first);
    for i in also_named(cands, targets, buses[0].device_id) {
        if buses.len() == MAX_BUSES {
            break;
        }
        buses.extend(bring_up_named(&cands[i], targets));
    }
    true
}
