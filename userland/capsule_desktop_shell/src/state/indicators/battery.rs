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

use nonos_libc::mk_battery_state;

use super::battery_text::{Ac, Battery, TimeLeft};

/// What the kernel says about the battery (`MkBatteryStatus` form 1,
/// `src/syscall/microkernel/battery.rs`): the charge and whether it is
/// charging, from the ACPI capsule's fresh report; no battery at all (the
/// firmware declares none: a desktop); or a battery whose charge cannot be
/// read, which the bar says in words instead of drawing a gauge.
pub fn percent() -> Battery {
    Battery::from_state(mk_battery_state())
}

/// The battery, the charger and the time left, from one read of the same
/// word.
pub fn reading() -> (Battery, Ac, TimeLeft) {
    let rc = mk_battery_state();
    (Battery::from_state(rc), Ac::from_state(rc), TimeLeft::from_state(rc))
}

/// What the bar's icons were said to show: network up and with no internet,
/// battery, charger, time left.
pub type StatusSaid = ((bool, bool), Battery, Ac, TimeLeft);

/// The machine's heat, which the ACPI service carries in the same word.
pub fn heat() -> super::heat_text::Heat {
    super::heat_text::Heat::from_state(mk_battery_state())
}
