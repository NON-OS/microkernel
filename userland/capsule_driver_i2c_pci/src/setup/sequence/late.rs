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

//! A controller that came up before the firmware declared any touchpad
//! (capsule_acpi had not published its records yet) is bound once a
//! declaration naming it appears, as setup binds one: the address, the
//! reach and the doorbell the declaration gives.

use super::bind::bind;
use crate::discover::{find_touchpad_addrs, AcpiTouchpad, Found, MAX_TARGETS};
use crate::driver::Driver;
use crate::transaction::Presence;

/// `driver`, bound now if a declaration names `dev`; and whether it was.
pub fn bind_late(driver: Driver, dev: &Found) -> (Driver, bool) {
    let mut buf = [AcpiTouchpad::default(); MAX_TARGETS];
    let t = find_touchpad_addrs(&mut buf);
    let targets: &[AcpiTouchpad] = &buf[..t];
    let Some(tg) = targets.iter().find(|tg| tg.names(dev)) else { return (driver, false) };
    let mut bound = bind(driver, dev, tg, Presence::Absent, targets);
    bound.declared_none = false;
    (bound, true)
}
