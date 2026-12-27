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

//! A Ryzen laptop's I2C keyboard with its interrupt line on a pin of the
//! AMDI0030 GPIO bank, through every part that ships: the pin armed and its
//! status taken by nonos_gpio, each ring queued for the keyboard's holder as
//! the GPIO driver queues it, read back over the wire the I2C controller
//! reads it by, answered by the controller's doorbell handler and acted on
//! by the HID driver's pass. The line is level or edge triggered, active
//! low as I2C-HID lines are; it may never fire; it may storm and be masked.
//! In each case the key arrives.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use i2c_transfer_proofs::bench::settled_platform;
use i2c_transfer_proofs::discover::AcpiTouchpad;
use i2c_transfer_proofs::gpio0::wire::{events, rang};
use i2c_transfer_proofs::gpio0::{asked_of, Doorbell};
use i2c_transfer_proofs::regs::{self, Attached};
use i2c_transfer_proofs::transaction::Presence;
use nonos_gpio::amd::AmdBank;
use nonos_gpio::amd_bits::{
    INTERRUPT_ENABLE, INTERRUPT_STS, LEVEL_TRIG, MASTER, PIN_STS, WAKE_STS,
};
use nonos_gpio::window::Window;
use nonos_gpio::{Delivery, Owner, Polarity, Router, Trigger};
use nonos_i2cmodel::{Bus, Command, Config, Designware, HidOverI2c, Shared};
use nonos_libc::{take_events, Served, INPUT_KIND_KEY_DOWN};
use nonos_policy_client::choose_layout;

use super::bus_service::{as_client, served};
use super::descs::KEYBOARD;
use super::fixture::HID_DESC_REG;
use super::gpio_queue::Queue;
use super::ryzen_tests::amdi0010;
use crate::drive::pass;
use crate::setup;
use crate::setup_list::KEY_DOWN;
use crate::state::State;

const KEYS: u8 = 0x3A;
const ME: u32 = 41;
/// The keyboard's GpioInt: pin 9 of the bank with _UID 0, and the device key
/// the GPIO driver files its rings under.
const PIN: u16 = 9;
const UID: u16 = 0;
const KEY: u64 = 0x5A_3A00;
const DOWN: [u8; 9] = [1, 0, 0, 0x51, 0, 0, 0, 0, 0];
const UP: [u8; 9] = [1, 0, 0, 0, 0, 0, 0, 0, 0];

/// The bank's window with the keyboard's pin wired to its interrupt line:
/// the pin reads low while the line is asserted, and an enabled pin latches
/// its status while asserted when level triggered, on the fall when edge.
struct Line {
    regs: BTreeMap<u32, u32>,
    keys: Shared<HidOverI2c>,
    /// Whether the keyboard's line reaches the pin at all.
    wired: Rc<Cell<bool>>,
    /// The line held asserted whatever is queued: a stuck or noisy line.
    stuck: Rc<Cell<bool>>,
    was: bool,
}

impl Line {
    fn at() -> u32 {
        u32::from(PIN) * 4
    }

    fn sample(&mut self) {
        let queued = self.wired.get() && self.keys.lock().pending_inputs() > 0;
        let asserted = queued || self.stuck.get();
        let v = *self.regs.get(&Self::at()).unwrap_or(&0);
        let mut v = if asserted { v & !PIN_STS } else { v | PIN_STS };
        let latch = if v & LEVEL_TRIG != 0 { asserted } else { asserted && !self.was };
        if v & INTERRUPT_ENABLE != 0 && latch {
            v |= INTERRUPT_STS;
        }
        self.was = asserted;
        self.regs.insert(Self::at(), v);
    }
}

impl Window for Line {
    fn read(&mut self, off: u32) -> u32 {
        if off == Self::at() {
            self.sample();
        }
        *self.regs.get(&off).unwrap_or(&0)
    }

    fn write(&mut self, off: u32, v: u32) {
        if off == MASTER {
            return;
        }
        let w1c = INTERRUPT_STS | WAKE_STS;
        let old = *self.regs.get(&off).unwrap_or(&0);
        self.regs.insert(off, (v & !w1c) | (old & w1c & !v));
    }
}

/// The GPIO driver's side: the bank, the router that owns its pins, and the
/// queue each holder's rings wait in.
struct Gpio {
    bank: AmdBank<Line>,
    router: Router,
    queue: Queue,
    stormed: u32,
}

impl Gpio {
    /// One turn of the GPIO driver's loop at `now`: rested pins unmasked,
    /// pending ones taken and delivered.
    fn turn(&mut self, now: u64) {
        let _ = self.router.rearm_rested(&mut self.bank, now);
        for d in self.router.interrupt(&mut self.bank, now) {
            match d {
                Delivery::Holder { device, pin } => self.queue.push(device, UID, pin),
                Delivery::Stormed { .. } => self.stormed += 1,
                Delivery::Acpi { .. } => {}
            }
        }
    }

    /// The answer to OP_EVENTS for `key`, as the GPIO driver encodes it: an
    /// OK status, the count, then each ring's _UID and pin.
    fn events(&mut self, key: u64) -> Vec<u8> {
        let waiting = self.queue.drain(key, 100);
        let mut r = 0i32.to_le_bytes().to_vec();
        r.push(waiting.len() as u8);
        for (uid, pin) in waiting {
            r.extend_from_slice(&uid.to_le_bytes());
            r.extend_from_slice(&pin.to_le_bytes());
        }
        r
    }
}

struct Laptop {
    keys: Shared<HidOverI2c>,
    gpio: Rc<RefCell<Gpio>>,
    wired: Rc<Cell<bool>>,
    stuck: Rc<Cell<bool>>,
    _served: Served,
    _attached: Attached,
}

impl Drop for Laptop {
    fn drop(&mut self) {
        asked_of(None);
    }
}

fn laptop(edge: bool) -> Laptop {
    let keys = Shared::new(HidOverI2c::new(KEYS, KEYBOARD.to_vec(), 2 + 9, 0x04F3, 0x0006));
    let amd = Config { tx_depth: 32, rx_depth: 32 };
    let attached = regs::attach(Designware::platform(amd, Bus::default().with(keys.clone())));
    let dev = amdi0010();
    let tg = AcpiTouchpad {
        addr: KEYS,
        desc_reg: HID_DESC_REG,
        host: Some(dev.device_id),
        gpio_pin: PIN,
        ..AcpiTouchpad::default()
    };
    let found = Presence::HidDescriptor(HID_DESC_REG);
    let mut d = settled_platform(0, &dev, &tg, found, &[tg]).expect("the AMD controller came up");
    d.doorbell = Some(Doorbell { key: KEY, uid: UID, pin: PIN });
    let (wired, stuck) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(false)));
    let line = Line {
        regs: BTreeMap::new(),
        keys: keys.clone(),
        wired: wired.clone(),
        stuck: stuck.clone(),
        was: false,
    };
    let mut gpio = Gpio {
        bank: AmdBank { window: line, len: 0x400 },
        router: Router::default(),
        queue: Queue::default(),
        stormed: 0,
    };
    let t = Trigger { edge, polarity: Polarity::Low };
    gpio.router.bind(&mut gpio.bank, PIN, Owner::Device(KEY), t).expect("the pin armed");
    let gpio = Rc::new(RefCell::new(gpio));
    let asked = gpio.clone();
    asked_of(Some(Box::new(move |db: &Doorbell| {
        let reply = asked.borrow_mut().events(db.key);
        let list = events(&reply)?.ok()?;
        Some(rang(&list, db.uid, db.pin))
    })));
    Laptop { keys, gpio, wired, stuck, _served: served(vec![d]), _attached: attached }
}

/// Run the GPIO driver and the HID driver side by side, a millisecond a turn.
fn run(l: &Laptop, state: &mut State, from: u64, to: u64) {
    for now in from..to {
        l.gpio.borrow_mut().turn(now);
        as_client(ME, || pass(state, now));
    }
}

fn set_up(l: &Laptop) -> State {
    choose_layout(None);
    let state = as_client(ME, || setup::run().expect("setup"));
    assert!(state.found() && state.keys.is_some(), "the keyboard on the AMD bus was not bound");
    let _ = l.keys.lock().take_commands();
    take_events();
    state
}

/// Press and let go of Down at `at`; when the key came, in milliseconds.
fn tap(l: &Laptop, state: &mut State, at: u64) -> Option<u64> {
    l.keys.lock().push_input(&DOWN);
    l.keys.lock().push_input(&UP);
    for now in at..at + 200 {
        run(l, state, now, now + 1);
        let came =
            take_events().iter().any(|e| e.kind == INPUT_KIND_KEY_DOWN && e.code == KEY_DOWN);
        if came {
            return Some(now - at);
        }
    }
    None
}

fn reads(l: &Laptop) -> usize {
    let read = |c: &&Command| matches!(c, Command::InputRead);
    l.keys.lock().take_commands().iter().filter(read).count()
}

#[test]
fn a_level_line_on_an_amd_pin_rings_the_key_in_and_a_quiet_one_reads_nothing() {
    let l = laptop(false);
    let mut state = set_up(&l);
    run(&l, &mut state, 1_000, 1_020);
    let came = tap(&l, &mut state, 1_020).expect("the key never came");
    assert!(came <= 20, "the key took {came} ms");
    assert!(state.doorbell.proven, "the AMD pin never rang the driver");
    run(&l, &mut state, 1_300, 1_400);
    let _ = reads(&l);
    run(&l, &mut state, 1_400, 2_000);
    assert_eq!(reads(&l), 0, "the keyboard was read with its line quiet");
}

#[test]
fn an_edge_line_on_an_amd_pin_rings_the_key_in() {
    let l = laptop(true);
    let mut state = set_up(&l);
    run(&l, &mut state, 1_000, 1_020);
    let came = tap(&l, &mut state, 1_020).expect("the key never came");
    assert!(came <= 20, "the key took {came} ms");
    assert!(state.doorbell.proven, "the AMD pin never rang the driver");
    run(&l, &mut state, 1_100, 1_500);
    assert_eq!(l.keys.lock().pending_inputs(), 0, "a report waits behind the edge it rang");
    let again = tap(&l, &mut state, 1_500).expect("the second key never came");
    assert!(again <= 20, "the second key took {again} ms");
}

#[test]
fn a_line_that_never_fires_still_brings_the_key_by_the_timer() {
    let l = laptop(false);
    l.wired.set(false);
    let mut state = set_up(&l);
    run(&l, &mut state, 1_000, 1_020);
    let came = tap(&l, &mut state, 1_020).expect("the key never came");
    assert!(came <= 20, "the key took {came} ms");
    assert!(!state.doorbell.proven, "a line that never rang is trusted");
}

#[test]
fn a_storming_line_is_masked_and_the_key_still_comes() {
    let l = laptop(false);
    let mut state = set_up(&l);
    l.stuck.set(true);
    run(&l, &mut state, 1_000, 2_600);
    assert_eq!(l.gpio.borrow().stormed, 1, "the storming pin was not masked once");
    let came = tap(&l, &mut state, 2_600).expect("the key never came");
    assert!(came <= 20, "the key took {came} ms behind a masked line");
}

#[test]
fn a_burst_longer_than_one_drain_behind_an_edge_all_arrives() {
    let l = laptop(true);
    let mut state = set_up(&l);
    run(&l, &mut state, 1_000, 1_020);
    let _ = tap(&l, &mut state, 1_020).expect("the key never came");
    run(&l, &mut state, 1_100, 1_500);
    for _ in 0..12 {
        l.keys.lock().push_input(&DOWN);
        l.keys.lock().push_input(&UP);
    }
    run(&l, &mut state, 1_500, 1_600);
    let downs = take_events().iter().filter(|e| e.kind == INPUT_KIND_KEY_DOWN).count();
    assert_eq!(downs, 12, "keys of the burst were left behind its one edge");
    assert_eq!(l.keys.lock().pending_inputs(), 0);
}
