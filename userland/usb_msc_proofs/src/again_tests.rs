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

//! driver.xhci0 answers `E_AGAIN` to a request it took too late to serve in
//! its caller's time, without touching the controller. The call of this
//! driver sends it again inside its window (capsule_driver_usb_msc
//! xhci/call.rs), so a read or write the queue held back is not lost as an
//! I/O error to the kernel; and the tries stop with the window, so the
//! answer to the kernel stays inside the kernel's own wait.

use crate::clock::at;
use crate::protocol::E_IO;
use crate::xhci::{device, enable_slot, script, setup, Window};

const XHCI_E_AGAIN: i32 = -11;
const CALL: &str = include_str!("../../capsule_driver_usb_msc/src/xhci/call.rs");
const SERVE: &str = include_str!("../../capsule_driver_usb_msc/src/server/serve.rs");
const RECOVER: &str = include_str!("../../capsule_driver_usb_msc/src/disk/recover.rs");
const STEP: &str = include_str!("../../capsule_driver_usb_msc/src/scan/step_window.rs");
const KERNEL_WAIT: &str = include_str!("../../../src/services/lifecycle/reply_wait.rs");

fn ms(src: &str, name: &str) -> u64 {
    let head = format!("const {name}: u64 = ");
    let at = src.find(&head).unwrap_or_else(|| panic!("{name}"));
    let rest = &src[at + head.len()..];
    rest[..rest.find(';').unwrap()].replace('_', "").parse().unwrap()
}

#[test]
fn a_request_refused_untouched_is_sent_again() {
    script(vec![]);
    setup(|d| d.refusals = 2);
    assert_eq!(enable_slot(0), Ok(1), "the slot, after two refusals");
    assert_eq!(device(|d| (d.refused, d.enabled)), (2, 1));
}

#[test]
fn a_controller_that_keeps_refusing_is_asked_a_bounded_number_of_times() {
    script(vec![]);
    setup(|d| d.refusals = 100);
    assert_eq!(enable_slot(0), Err(XHCI_E_AGAIN), "what the controller said");
    assert_eq!(device(|d| (d.refused, d.enabled)), (4, 0), "the first call and three more");
}

#[test]
fn a_window_spent_on_refusals_asks_no_more() {
    script(vec![]);
    setup(|d| {
        d.refusals = 100;
        d.call_ms = 6;
    });
    let start = at();
    let got = {
        let _w = Window::open(10);
        enable_slot(0)
    };
    assert!(got.is_err());
    assert_eq!(device(|d| d.refused), 2, "the window had room for two");
    assert!(at() - start <= 12, "held {} ms", at() - start);
}

#[test]
fn only_an_untouched_refusal_is_sent_again() {
    script(vec![]);
    setup(|d| d.silent_ms = Some(1));
    assert_eq!(enable_slot(0), Err(E_IO), "an error of the transfer is not asked again");
    assert_eq!(device(|d| (d.refused, d.calls)), (0, 1), "one call");
    assert!(CALL.contains("Err(status) if asks_again(status, tries) => tries += 1,"));
}

/// The longest a block request of the kernel takes, its tries again inside
/// the request window: the window, the reset after a failed command with a
/// window of its own, and a check step that keeps the device before it.
#[test]
fn the_worst_block_request_fits_inside_the_kernel_wait() {
    let worst = ms(SERVE, "REQUEST_MS") + ms(RECOVER, "RECOVERY_MS") + ms(STEP, "STEP_MS");
    let kernel = ms(KERNEL_WAIT, "SLOW_BUDGET_MS");
    assert!(worst < kernel, "{worst} ms against the kernel's {kernel} ms");
}
