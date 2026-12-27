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

//! A sensor hub and a touchpad declared on one controller, the hub bound
//! first because it answered the probe. The HID driver reads the hub, will
//! not drive it, and gives it back; the controller falls back to the
//! touchpad, which the next ask names and the driver binds. The service is
//! the shipping controller's handlers for every op the driver sends.

use i2c_transfer_proofs::bench::{controller, settled, GEMINI_LAKE_HZ};
use i2c_transfer_proofs::discover::AcpiTouchpad;
use i2c_transfer_proofs::driver::Driver;
use i2c_transfer_proofs::protocol::{
    parse, response, E_BAD_OP, E_INVAL, IPC_PAYLOAD_MAX, OP_ACPI_HID, OP_REFUSE_HID, OP_TRANSFER,
};
use i2c_transfer_proofs::regs::{self, Attached};
use i2c_transfer_proofs::server::handlers::{acpi_hid, refuse_hid, transfer};
use i2c_transfer_proofs::transaction::Presence;
use nonos_i2cmodel::{touchpad, Bus, Config, Designware, HidOverI2c, Shared};
use nonos_libc::{serve, take_reply, Served, SERVICE_PID};

use super::fixture::{HID_DESC_REG, MAX_INPUT, PAD};
use crate::setup;

const HUB: u8 = 0x2C;

/// A vendor collection of eight bytes: no pointer, no keys.
const VENDOR: &[u8] = &[
    0x06, 0x00, 0xFF, 0x09, 0x01, 0xA1, 0x01, 0x15, 0x00, 0x26, 0xFF, 0x00, 0x75, 0x08, 0x95, 0x08,
    0x09, 0x01, 0x81, 0x02, 0xC0,
];

fn here(addr: u8) -> AcpiTouchpad {
    let id = controller().device_id;
    AcpiTouchpad { addr, desc_reg: HID_DESC_REG, host: Some(id), ..AcpiTouchpad::default() }
}

fn service(c: &Driver, req: &[u8], resp: &mut [u8]) -> i64 {
    let Some((request, body)) = parse(req) else { return E_INVAL as i64 };
    let mut out = [0u8; IPC_PAYLOAD_MAX];
    match request.op {
        OP_TRANSFER => transfer::handle(c, SERVICE_PID, &request, body, &mut out),
        OP_ACPI_HID => acpi_hid::handle(c, SERVICE_PID, &request, &mut out),
        OP_REFUSE_HID => refuse_hid::handle(c, SERVICE_PID, &request, body, &mut out),
        _ => {
            let n = response(request.op, request.request_id, E_BAD_OP, &[], &mut out);
            resp[..n].copy_from_slice(&out[..n]);
            return n as i64;
        }
    }
    let reply = take_reply().map(|(_, bytes)| bytes).unwrap_or_default();
    resp[..reply.len()].copy_from_slice(&reply);
    reply.len() as i64
}

struct HubAndPad {
    _served: Served,
    _attached: Attached,
}

fn hub_then_pad() -> HubAndPad {
    let hub = Shared::new(HidOverI2c::new(HUB, VENDOR.to_vec(), 10, 0x04F3, 0x0101));
    let pad =
        Shared::new(HidOverI2c::new(PAD, touchpad::report_descriptor(), MAX_INPUT, 0x04F3, 0x3028));
    let bus = Bus::default().with(hub).with(pad);
    let attached = regs::attach(Designware::new(Config::LPSS, bus));
    let targets = [here(HUB), here(PAD)];
    let c = settled(GEMINI_LAKE_HZ, &targets[0], Presence::HidDescriptor(HID_DESC_REG), &targets)
        .expect("bind");
    let served = serve(move |req, resp| service(&c, req, resp));
    HubAndPad { _served: served, _attached: attached }
}

#[test]
fn a_device_given_back_lets_the_touchpad_on_the_same_bus_be_driven() {
    let _rig = hub_then_pad();
    let mut state = setup::run().expect("setup");
    assert!(!state.found() && !state.done, "the hub was bound, or the search ended");
    setup::reprobe(&mut state);
    assert!(state.found(), "the touchpad was not named after the hub was given back");
    assert_eq!(state.addr, PAD);
    assert!(state.touch_layout.is_absolute_touch(), "bound, but not as the touchpad");
}
