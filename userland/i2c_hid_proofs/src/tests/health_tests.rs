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

//! The health answer as each sender gets it: the kernel the whole of it,
//! setup, or any other capsule, the found flag and the keyboard byte with
//! every count, address and port zero, so a capsule learns whether a
//! keyboard is there and nothing of what is typed or when.

use nonos_i2cmodel::HidOverI2c;
use nonos_libc::{take_events, take_reply};
use nonos_policy_client::choose_layout;

use super::descs::{CTRL_A, KEYBOARD};
use super::fixture::{rig_with, Rig, HID_DESC_REG, PAD};
use crate::input::poll;
use crate::protocol::{Request, E_OK, HDR_LEN, IPC_PAYLOAD_MAX, OP_HEALTHCHECK};
use crate::server::handlers::health;
use crate::setup;
use crate::state::State;

const SETUP: u32 = 77;

/// The body of the health answer `pid` is sent, once it is seen to go to it
/// with an OK status.
fn asked_by(state: &State, pid: u32) -> Vec<u8> {
    let mut out = [0u8; IPC_PAYLOAD_MAX];
    health::handle(state, pid, &Request { op: OP_HEALTHCHECK, request_id: 7 }, &mut out);
    let (to, reply) = take_reply().expect("the handler replied");
    assert_eq!(to, pid, "the answer went to another process");
    assert_eq!(reply[HDR_LEN..HDR_LEN + 4], E_OK.to_le_bytes());
    reply[HDR_LEN + 4..].to_vec()
}

/// A keyboard bound and typed on, so every count of the answer has moved.
fn typed_on() -> (Rig, State) {
    choose_layout(None);
    let device = HidOverI2c::new(PAD, KEYBOARD.to_vec(), 2 + CTRL_A.len() as u16, 0x04F3, 0x0001);
    let r = rig_with(device, Some((PAD, HID_DESC_REG)));
    let mut state = setup::run().expect("setup");
    r.pad.lock().push_input(&CTRL_A);
    poll(&mut state);
    take_events();
    (r, state)
}

#[test]
fn the_kernel_is_told_the_whole_answer() {
    let (_r, state) = typed_on();
    let whole = asked_by(&state, 0);
    assert_eq!(whole.len(), 56);
    assert_eq!((whole[0], whole[1], whole[2]), (1, PAD, 0b01));
    let count = |at: usize| u64::from_le_bytes(whole[at..at + 8].try_into().expect("8 bytes"));
    assert!(count(32) > 0 && count(40) > 0, "the polls and reports were not told");
}

#[test]
fn setup_is_told_the_keyboard_and_not_one_count() {
    let (_r, state) = typed_on();
    let told = asked_by(&state, SETUP);
    assert_eq!(told.len(), 56, "the answer changed shape");
    assert_eq!((told[0], told[2]), (1, 0b01), "the keyboard was not told");
    for (at, b) in told.iter().enumerate().filter(|(at, _)| ![0, 2].contains(at)) {
        assert_eq!(*b, 0, "byte {at} of the answer to setup is not zero");
    }
}
