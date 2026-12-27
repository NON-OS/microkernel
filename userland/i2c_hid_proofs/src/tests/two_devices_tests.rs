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

//! A touchpad and a keyboard on one laptop, driven at once by two HID
//! driver processes through the shipping controller handlers: on one
//! controller, both answering setup's probe, and on two controllers, one
//! device each. Each process binds its own device, its reports post its
//! own events, and neither reaches the other's device.

use std::cell::Cell;

use i2c_transfer_proofs::bench::{controller, settled_at, GEMINI_LAKE_HZ};
use i2c_transfer_proofs::discover::{AcpiTouchpad, Found};
use i2c_transfer_proofs::driver::Driver;
use i2c_transfer_proofs::protocol::{
    parse, response, E_BAD_OP, E_INVAL, IPC_PAYLOAD_MAX, OP_ACPI_HID, OP_PROBE, OP_REFUSE_HID,
    OP_TRANSFER,
};
use i2c_transfer_proofs::regs::{self, Attached};
use i2c_transfer_proofs::server::handlers::{acpi_hid, probe, refuse_hid, transfer};
use i2c_transfer_proofs::server::route::bus_for;
use i2c_transfer_proofs::transaction::Presence;
use nonos_i2cmodel::touchpad::{self, touch_report, Touch};
use nonos_i2cmodel::{Bus, Config, Designware, HidOverI2c, Shared};
use nonos_libc::{
    serve, take_events, take_reply, Served, INPUT_KIND_KEY_DOWN, INPUT_KIND_POINTER_ABS,
    INPUT_KIND_POINTER_REL,
};
use nonos_policy_client::choose_layout;

use super::descs::KEYBOARD;
use super::fixture::{HID_DESC_REG, MAX_INPUT, PAD};
use crate::setup;
use crate::state::State;

const KEYS: u8 = 0x2C;
const TOUCH: u32 = 41;
const TYPE: u32 = 43;
/// The second controller's register window on the bench.
const SECOND: u64 = 0x1000;
const A_DOWN: [u8; 9] = [1, 0, 0, 0x04, 0, 0, 0, 0, 0];

thread_local! {
    /// The HID driver process the next call to the controller comes from.
    static CLIENT: Cell<u32> = const { Cell::new(0) };
}

/// Run `f` as the HID driver process `pid`.
fn as_client<R>(pid: u32, f: impl FnOnce() -> R) -> R {
    CLIENT.with(|c| c.set(pid));
    f()
}

fn service(buses: &[Driver], req: &[u8], resp: &mut [u8]) -> i64 {
    let Some((request, body)) = parse(req) else { return E_INVAL as i64 };
    let pid = CLIENT.with(Cell::get);
    let Some(c) = bus_for(buses, pid) else { return E_INVAL as i64 };
    let mut out = [0u8; IPC_PAYLOAD_MAX];
    match request.op {
        OP_TRANSFER => transfer::handle(c, pid, &request, body, &mut out),
        OP_PROBE => probe::handle(c, pid, &request, body, &mut out),
        OP_ACPI_HID => acpi_hid::handle(c, pid, &request, &mut out),
        OP_REFUSE_HID => refuse_hid::handle(c, pid, &request, body, &mut out),
        _ => {
            let n = response(request.op, request.request_id, E_BAD_OP, &[], &mut out);
            resp[..n].copy_from_slice(&out[..n]);
            return n as i64;
        }
    }
    let reply = take_reply().expect("the handler replied");
    assert_eq!(reply.0, pid, "a reply went to another process");
    resp[..reply.1.len()].copy_from_slice(&reply.1);
    reply.1.len() as i64
}

fn pad() -> Shared<HidOverI2c> {
    Shared::new(HidOverI2c::new(PAD, touchpad::report_descriptor(), MAX_INPUT, 0x04F3, 0x3028))
}

fn keyboard() -> Shared<HidOverI2c> {
    Shared::new(HidOverI2c::new(KEYS, KEYBOARD.to_vec(), 2 + 9, 0x04F3, 0x0001))
}

struct Laptop {
    pad: Shared<HidOverI2c>,
    keys: Shared<HidOverI2c>,
    _served: Served,
    _attached: Vec<Attached>,
}

fn on(id: u64, addr: u8) -> AcpiTouchpad {
    AcpiTouchpad { addr, desc_reg: HID_DESC_REG, host: Some(id), ..AcpiTouchpad::default() }
}

/// Both devices on the one controller, both answering setup's probe.
fn one_controller() -> Laptop {
    let (pad, keys) = (pad(), keyboard());
    let bus = Bus::default().with(pad.clone()).with(keys.clone());
    let attached = vec![regs::attach(Designware::new(Config::LPSS, bus))];
    let dev = controller();
    let targets = [on(dev.device_id, PAD), on(dev.device_id, KEYS)];
    let found = Presence::HidDescriptor(HID_DESC_REG);
    let d = settled_at(0, &dev, GEMINI_LAKE_HZ, &targets[0], found, &targets).expect("bind");
    let buses = vec![d];
    let served = serve(move |req, resp| service(&buses, req, resp));
    Laptop { pad, keys, _served: served, _attached: attached }
}

/// The touchpad on one controller, the keyboard on another.
fn two_controllers() -> Laptop {
    let (pad, keys) = (pad(), keyboard());
    let a = controller();
    let b = Found { device_id: 2, pci_device: 0x31AE, ..controller() };
    let attached = vec![
        regs::attach(Designware::new(Config::LPSS, Bus::default().with(pad.clone()))),
        regs::attach_at(SECOND, Designware::new(Config::LPSS, Bus::default().with(keys.clone()))),
    ];
    let targets = [on(a.device_id, PAD), on(b.device_id, KEYS)];
    let found = Presence::HidDescriptor(HID_DESC_REG);
    let first = settled_at(0, &a, GEMINI_LAKE_HZ, &targets[0], found, &targets).expect("bind");
    let second =
        settled_at(SECOND, &b, GEMINI_LAKE_HZ, &targets[1], found, &targets).expect("bind");
    let buses = vec![first, second];
    let served = serve(move |req, resp| service(&buses, req, resp));
    Laptop { pad, keys, _served: served, _attached: attached }
}

/// Both processes set up, the touchpad's first, then each device sends a
/// report and each process polls once.
fn both_driven() -> (State, State) {
    choose_layout(None);
    let touch = as_client(TOUCH, || setup::run().expect("the touchpad driver's setup"));
    let typed = as_client(TYPE, || setup::run().expect("the keyboard driver's setup"));
    take_events();
    (touch, typed)
}

fn check_both(l: &Laptop, mut touch: State, mut typed: State) {
    assert_eq!((touch.addr, typed.addr), (PAD, KEYS), "each process bound its own device");
    assert!(touch.keys.is_none() && typed.keys.is_some(), "the keyboard was not read as one");
    l.keys.lock().push_input(&A_DOWN);
    as_client(TYPE, || crate::input::poll(&mut typed));
    let keys = take_events();
    assert!(keys.iter().any(|e| e.kind == INPUT_KIND_KEY_DOWN && e.code == u32::from(b'a')));
    for x in [300, 340, 380] {
        l.pad.lock().push_input(&touch_report(&Touch::finger(x, 200)));
        as_client(TOUCH, || crate::input::poll(&mut touch));
    }
    let moved = take_events();
    let pointer = [INPUT_KIND_POINTER_ABS, INPUT_KIND_POINTER_REL];
    assert!(
        moved.iter().any(|e| pointer.contains(&e.kind)),
        "the touch posted no pointer: {moved:?}"
    );
    assert!(moved.iter().all(|e| e.kind != INPUT_KIND_KEY_DOWN), "the pad's report posted a key");
}

#[test]
fn a_touchpad_and_a_keyboard_on_one_controller_are_both_driven() {
    let l = one_controller();
    let (touch, typed) = both_driven();
    check_both(&l, touch, typed);
}

#[test]
fn a_touchpad_and_a_keyboard_on_two_controllers_are_both_driven() {
    let l = two_controllers();
    let (touch, typed) = both_driven();
    check_both(&l, touch, typed);
}
