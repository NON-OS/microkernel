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

//! The search for a pad asks often for thirty seconds from the first probe,
//! however often it asks, then less often and never stops: a pad that
//! comes up late is driven, a bus with none costs an ask a minute at most,
//! and the window passing is said once.

use std::cell::Cell;
use std::rc::Rc;

use i2c_transfer_proofs::bench::{driver, GEMINI_LAKE_HZ};
use i2c_transfer_proofs::protocol::{parse, response, E_OK, OP_ACPI_HID};
use i2c_transfer_proofs::regs;
use nonos_i2cmodel::touchpad::report_descriptor;
use nonos_i2cmodel::{Bus, Command, Config, Designware, HidOverI2c, Shared};
use nonos_libc::{mk_idle_ms, mk_uptime_ms, serve, take_debug};

use super::fixture::{pad, rig_with, HID_DESC_REG, MAX_INPUT, PAD};
use super::recorder::recorded;
use super::service::service;
use crate::drive::pass;
use crate::setup::{self, reprobe_rest_ms, PROBE_WINDOW_MS};

#[test]
fn the_rest_between_asks_grows_after_the_window_to_a_minute() {
    assert_eq!(reprobe_rest_ms(0), 500);
    assert_eq!(reprobe_rest_ms(PROBE_WINDOW_MS - 1), 500);
    assert_eq!(reprobe_rest_ms(PROBE_WINDOW_MS), 1_000);
    assert_eq!(reprobe_rest_ms(PROBE_WINDOW_MS + 40_000), 10_000);
    assert_eq!(reprobe_rest_ms(u64::MAX), 60_000);
}

#[test]
fn a_bus_with_no_pad_is_asked_less_often_after_thirty_seconds_and_never_given_up() {
    let stray = HidOverI2c::new(0x3A, report_descriptor(), MAX_INPUT, 0x04F3, 0x3028);
    let r = recorded(stray, None, None);
    let start = mk_uptime_ms();
    let mut state = setup::run().expect("setup");
    (0..200).for_each(|_| setup::reprobe(&mut state));
    assert!(!state.window_said, "the window passed after {} fast probes", state.probes);
    mk_idle_ms((start + 29_000 - mk_uptime_ms()).max(0) as u64);
    setup::reprobe(&mut state);
    assert!(!state.window_said, "the window passed before thirty seconds");
    mk_idle_ms(1_500);
    setup::reprobe(&mut state);
    assert!(state.window_said && !state.done, "given up after thirty seconds");
    let asked = r.calls.borrow().len();
    let since = state.probe_since_ms;
    let hour = since + 3_600_000;
    let mut now = since + PROBE_WINDOW_MS;
    while now < hour {
        pass(&mut state, now);
        now += 50;
    }
    let more = r.calls.borrow().len() - asked;
    assert!(more > 10 && more < 90, "{more} asks in an hour past the window");
    assert_eq!(take_debug().iter().filter(|l| l.contains("came up")).count(), 1, "said once");
}

#[test]
fn a_pad_that_comes_up_after_the_window_is_driven() {
    let pad = Shared::new(pad());
    let _attached = regs::attach(Designware::new(Config::LPSS, Bus::default().with(pad.clone())));
    let controller = driver(GEMINI_LAKE_HZ, PAD).expect("controller bring-up");
    let named = Rc::new(Cell::new(false));
    let shown = named.clone();
    let _served = serve(move |req, resp| match parse(req) {
        Some((r, _)) if r.op == OP_ACPI_HID && !shown.get() => {
            response(r.op, r.request_id, E_OK, &[], resp) as i64
        }
        _ => service(&controller, req, resp),
    });
    let mut state = setup::run().expect("setup");
    let since = state.probe_since_ms;
    let mut now = since;
    while now < since + PROBE_WINDOW_MS + 120_000 {
        pass(&mut state, now);
        now += 100;
    }
    assert!(!state.found() && !state.done, "nothing to find yet, and not given up");
    named.set(true);
    while now < since + PROBE_WINDOW_MS + 300_000 && !state.found() {
        pass(&mut state, now);
        now += 100;
    }
    assert!(state.found(), "the pad that came up late was never bound");
}

#[test]
fn a_pad_whose_report_descriptor_never_reads_is_put_to_sleep_and_asked_less_often() {
    // wReportDescLength 1100 is past what setup reads.
    let device = HidOverI2c::new(PAD, vec![0x05; 1100], MAX_INPUT, 0x04F3, 0x3028);
    let r = rig_with(device, Some((PAD, HID_DESC_REG)));
    let mut state = setup::run().expect("setup");
    (0..100).for_each(|_| setup::reprobe(&mut state));
    mk_idle_ms(31_000);
    setup::reprobe(&mut state);
    assert!(state.window_said && !state.done && !state.found());
    let lines = take_debug();
    let said = |what: &str| lines.iter().filter(|l| l.contains(what)).count();
    assert_eq!(said("retrying"), 1, "the retrying line, once: {lines:?}");
    assert_eq!(said("came up"), 1, "the window passing, said: {lines:?}");
    let last = r.pad.lock().take_commands().pop();
    assert_eq!(last, Some(Command::SetPower { sleep: true }), "left powered on");
}
