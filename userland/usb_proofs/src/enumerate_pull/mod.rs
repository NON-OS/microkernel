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

//! The driver's own enumeration pass (`run`), the port setup that gives a
//! slot back when nothing is bound on it (`configure_port`), the address
//! step (`bind`) and the unplug path (`forget`), driven against a device
//! that is pulled out at each step of its enumeration. The descriptor reads
//! and the SET_CONFIGURATION are played by `classify` here.

#[path = "../../../capsule_driver_usb_hid/src/orchestrator/enumerate/bind.rs"]
mod bind;
mod classify;
#[path = "../../../capsule_driver_usb_hid/src/orchestrator/enumerate/configure_port.rs"]
mod configure_port;
#[path = "../../../capsule_driver_usb_hid/src/orchestrator/enumerate/constants.rs"]
mod constants;
#[path = "../../../capsule_driver_usb_hid/src/orchestrator/enumerate/forget.rs"]
mod forget;
#[path = "../../../capsule_driver_usb_hid/src/orchestrator/enumerate/root_ports.rs"]
mod root_ports;
#[path = "../../../capsule_driver_usb_hid/src/orchestrator/enumerate/run.rs"]
mod run;
#[path = "../../../capsule_driver_usb_hid/src/orchestrator/enumerate/say_port.rs"]
mod say_port;

use crate::enumerate::{devices, drop_port, gone_line, types};

#[cfg(test)]
mod afresh_tests;
mod pull_tests;
mod sweep_tests;
