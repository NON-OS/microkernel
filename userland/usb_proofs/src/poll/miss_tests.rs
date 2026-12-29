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

//! A read of an endpoint that driver.xhci0 never answers: the call ends at
//! its bound, and the device is forgotten and taken up afresh, so a
//! keyboard comes back by itself once the controller driver serves again.
//! With no bound the call never ended, and the driver held every keyboard
//! and mouse on that controller for good.

use super::drain_endpoint::{drain_endpoint, Drained};
use crate::descriptors::HidKind;
use crate::endpoints::ep;
use crate::state::State;
use crate::xhci::interrupt::{clear, fail, miss};

const CALL: &str = include_str!("../../../capsule_driver_usb_hid/src/xhci/call.rs");
const RUN: &str = include_str!("../../../capsule_driver_usb_hid/src/orchestrator/poll/run.rs");
const FORGET: &str =
    include_str!("../../../capsule_driver_usb_hid/src/orchestrator/enumerate/forget.rs");

#[test]
fn a_read_with_no_answer_names_its_port_to_take_up_afresh() {
    nonos_libc::reset();
    clear();
    let (mut state, mut buf) = (State::new(), [0u8; 64]);
    let mut kbd = ep(1, 4, 3, HidKind::Keyboard);
    miss(3);
    let d = drain_endpoint(&mut state, &mut kbd, &mut buf, 1_000);
    assert!(d.failed);
    assert_eq!(d.missed, Some(kbd.root_port), "the port of the keyboard");
}

#[test]
fn a_read_the_controller_answered_with_an_error_is_not_a_miss() {
    nonos_libc::reset();
    clear();
    let (mut state, mut buf) = (State::new(), [0u8; 64]);
    let mut kbd = ep(1, 4, 3, HidKind::Keyboard);
    fail(3);
    let d = drain_endpoint(&mut state, &mut kbd, &mut buf, 1_000);
    assert_eq!((d.failed, d.missed), (true, None));
}

#[test]
fn a_miss_on_any_endpoint_is_kept_when_polls_are_put_together() {
    let missed = Drained { heard: false, failed: true, missed: Some(4) };
    assert_eq!(Drained::default().with(missed).missed, Some(4));
    assert_eq!(missed.with(Drained::default()).missed, Some(4));
}

#[test]
fn every_call_is_bounded_and_a_miss_takes_the_device_up_afresh() {
    assert!(
        CALL.contains("ipc_call(port as u64, &req[..total_req], &mut resp[..], CALL_TIMEOUT_MS)")
    );
    assert!(CALL.contains("pub const CALL_TIMEOUT_MS: u64 = 12_000;"));
    assert!(CALL.contains("if n == E_TIMEDOUT {\n        return Err(XhciClientError::TimedOut);"));
    assert!(!CALL.contains("&mut resp[..], 0)"), "a call with no bound");
    assert!(RUN.contains(
        "if let Some(port) = host.missed {\n                take_afresh(xhci_port, port, &mut held.roots, &mut held.devs);"
    ));
    assert!(
        FORGET.contains("    forget(xhci_port, port, &mut roots.tries[usize::from(port)], devs);")
    );
    assert!(FORGET.contains(
        "    *tried = 0;\n    let slots = drop_port(&mut devs.eps, port, &mut devs.leaving);"
    ));
}
