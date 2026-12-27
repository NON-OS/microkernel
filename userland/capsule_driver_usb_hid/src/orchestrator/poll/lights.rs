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

//! The Caps Lock light of a keyboard, brought in line with its lock after
//! each report: SET_REPORT(Output) to its interface, with the output report
//! in the data stage (HID 1.11, 7.2.2): a boot keyboard's one byte, or the
//! report its descriptor lays out, under its report ID. Sent once per
//! change, so a keyboard that refuses it is not asked again until the lock
//! changes; a report that changes nothing sends nothing.

use crate::orchestrator::enumerate::HidEndpoint;
use crate::xhci::{control_out, Setup};

const RT_CLASS_INTERFACE_OUT: u8 = 0x21;
const SET_REPORT: u8 = 0x09;
const OUTPUT_REPORT: u16 = 2 << 8;

pub(super) fn sync_lights(ep: &mut HidEndpoint) {
    let Some(caps) = ep.dev.caps() else { return };
    if u8::from(caps) == ep.lit {
        return;
    }
    ep.lit = u8::from(caps);
    let Some((id, report, n)) = ep.dev.light_report(caps) else { return };
    let value = OUTPUT_REPORT | u16::from(id);
    let setup = Setup::new(RT_CLASS_INTERFACE_OUT, SET_REPORT, value, ep.iface.into(), n as u16);
    let _ = control_out(ep.port, ep.slot, setup, &report[..n]);
}
