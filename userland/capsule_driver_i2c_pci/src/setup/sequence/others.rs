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

//! A controller beyond the first that a declared device names, brought up
//! and bound as the first is: to a declared device on it that returns its
//! HID descriptor, else to the first declared there, while it sleeps.

use nonos_libc::mk_device_release;

use super::bind::bind;
use super::bring_up_one::bring_up_one;
use super::order::standard_mode;
use crate::discover::{AcpiTouchpad, Found};
use crate::driver::Driver;
use crate::transaction::{probe_hid, Presence};

pub(super) fn bring_up_named(dev: &Found, targets: &[AcpiTouchpad]) -> Option<Driver> {
    let driver = bring_up_one(*dev, standard_mode(dev, targets)).ok()?;
    let mut here = targets.iter().filter(|t| t.addressed() && t.names(dev));
    let Some(first) = here.clone().next() else {
        let _ = mk_device_release(driver.device_id);
        return None;
    };
    let answered = here.find_map(|tg| match probe_hid(&driver, tg.addr, tg.desc_reg) {
        Ok(found @ Presence::HidDescriptor(_)) => Some((*tg, found)),
        _ => None,
    });
    let (tg, found) = answered.unwrap_or((*first, Presence::Absent));
    Some(bind(driver, dev, &tg, found, targets))
}
