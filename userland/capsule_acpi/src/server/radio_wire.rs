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

//! RADIO_SWITCH (25): the laptop's radio switch as firmware reports it,
//! for Settings, so it can say the switch is off for a wireless card whose
//! driver cannot read it. The body, 24 bytes: the kind u8 (1 a Dell radio
//! button device, 2 a ThinkPad hotkey device), seven zero bytes, then two
//! u64s as the firmware gave them: Dell CRBT and GRBT, ThinkPad WLSW and
//! 0. What they mean is decoded by the asker. ENOENT when the firmware
//! lists neither device, EIO when one is listed and its method does not
//! answer. Read only: nothing is written to firmware.

use crate::boot::{evaluator, Acpi};
use crate::server::protocol::{EIO, ENOENT};
use alloc::vec::Vec;
use nonos_aml::radio_switch::{radio_switch_device, read};

pub fn radio_switch(acpi: &mut Acpi) -> (i32, Vec<u8>) {
    let Some((source, dev)) = radio_switch_device(&acpi.devices) else {
        return (ENOENT, Vec::new());
    };
    match read(&mut acpi.aml, &mut evaluator(&mut acpi.host), source, dev) {
        Some(r) => (0, r.body().to_vec()),
        None => (EIO, Vec::new()),
    }
}
