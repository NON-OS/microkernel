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

//! A Ryzen 5000 laptop's I2C keyboard, from the bus up: the controller is the
//! AMDI0010 platform DesignWare core firmware declares in ACPI, its source
//! clock 150 MHz and its FIFOs 32 deep (as recalled from AMD's platform
//! documents, unverified), brought up by the shipping bus driver; the
//! keyboard on it is bound by the shipping HID driver; and its Down arrow
//! moves setup's layout list one row.

use i2c_transfer_proofs::bench::settled_platform;
use i2c_transfer_proofs::discover::{AcpiTouchpad, Found};
use i2c_transfer_proofs::regs::{self, Attached};
use i2c_transfer_proofs::transaction::Presence;
use nonos_i2cmodel::{Bus, Config, Designware, HidOverI2c, Shared};
use nonos_keymap::POLICY_LAYOUTS;
use nonos_libc::{take_events, Served, INPUT_KIND_KEY_DOWN};
use nonos_policy_client::choose_layout;

use super::bus_service::{as_client, served};
use super::descs::KEYBOARD;
use super::fixture::HID_DESC_REG;
use crate::input::poll;
use crate::setup;
use crate::setup_list::{list_nav::moved, KEY_DOWN};

const KEYS: u8 = 0x3A;
const ME: u32 = 41;
/// HID usage 0x51, the Down arrow, alone in the keys of report id 1.
const DOWN: [u8; 9] = [1, 0, 0, 0x51, 0, 0, 0, 0, 0];
const UP: [u8; 9] = [1, 0, 0, 0, 0, 0, 0, 0, 0];

/// The AMDI0010 controller as discovery lists it: a platform record, its
/// clock as the kernel's broker gives an AMD id.
pub(super) fn amdi0010() -> Found {
    Found {
        device_id: 0x10,
        bar0_size: 0x1000,
        pci_device: 0,
        clock_hz: 150_000_000,
        family: "acpi-lpss",
        is_acpi: true,
    }
}

struct Laptop {
    keys: Shared<HidOverI2c>,
    _served: Served,
    _attached: Attached,
}

fn ryzen_laptop() -> Laptop {
    let keys = Shared::new(HidOverI2c::new(KEYS, KEYBOARD.to_vec(), 2 + 9, 0x04F3, 0x0005));
    let amd = Config { tx_depth: 32, rx_depth: 32 };
    let attached = regs::attach(Designware::platform(amd, Bus::default().with(keys.clone())));
    let dev = amdi0010();
    let tg = AcpiTouchpad {
        addr: KEYS,
        desc_reg: HID_DESC_REG,
        host: Some(dev.device_id),
        ..AcpiTouchpad::default()
    };
    let found = Presence::HidDescriptor(HID_DESC_REG);
    let d = settled_platform(0, &dev, &tg, found, &[tg]).expect("the AMD controller came up");
    Laptop { keys, _served: served(vec![d]), _attached: attached }
}

#[test]
fn the_amdi0010_keyboards_down_arrow_moves_setups_layout_list() {
    choose_layout(None);
    let l = ryzen_laptop();
    let mut state = as_client(ME, || setup::run().expect("setup"));
    assert!(state.found() && state.keys.is_some(), "the keyboard on the AMD bus was not bound");
    take_events();
    for report in [DOWN, UP] {
        l.keys.lock().push_input(&report);
        as_client(ME, || poll(&mut state));
    }
    let down = take_events().into_iter().find(|e| e.kind == INPUT_KIND_KEY_DOWN).expect("a key");
    assert_eq!(down.code, KEY_DOWN, "the Down arrow came as another key");
    let mut sel = 0u8;
    assert!(moved(&mut sel, POLICY_LAYOUTS.len() as u8, down.code), "setup's list took no key");
    assert_eq!(sel, 1, "the layout list did not move one row");
}
