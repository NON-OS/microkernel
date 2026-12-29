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

//! net.ntp waits for net.udp no longer than `CALL_WAIT_MS` on any call, and
//! a call with no answer fails, saying so once for the op until one is
//! answered. With no bound, one answer net.udp lost or never sent held
//! net.ntp for good, and no sync came then or later.

use nonos_libc::{answer_none, last_timeout_ms, serial, set_responder, take_lines};

use crate::udp_client::{bind, recv_from, send_to};

const UDP_PORT: u32 = 7;
const LOCAL_PORT: u16 = 50_123;
/// The bound net.ntp gives each call (udp_client/call.rs).
const CALL_WAIT_MS: u64 = 1_000;
const E_RX_EMPTY: u16 = 8;
// Inside the three seconds of the exchange of a sync (sync.rs).
const _: () = assert!(CALL_WAIT_MS < 3_000);

/// A net.udp answer: the op asked, `errno`, no body.
fn answer(op: u16, errno: u16) -> Vec<u8> {
    let mut out = vec![0u8; 20];
    out[0..4].copy_from_slice(&0x4E55_4450u32.to_le_bytes());
    out[4..6].copy_from_slice(&1u16.to_le_bytes());
    out[6..8].copy_from_slice(&op.to_le_bytes());
    out[8..10].copy_from_slice(&errno.to_le_bytes());
    out
}

/// net.udp answering each op at once, a receive with nothing queued.
fn answering() {
    answer_none(false);
    set_responder(|_, req| {
        let op = u16::from_le_bytes([req[6], req[7]]);
        answer(op, if op == 5 { E_RX_EMPTY } else { 0 })
    });
    take_lines();
}

fn said() -> Vec<String> {
    take_lines().into_iter().map(|l| String::from_utf8_lossy(&l).into_owned()).collect()
}

#[test]
fn every_call_to_net_udp_waits_no_longer_than_the_bound() {
    let _guard = serial();
    answering();
    assert!(bind(UDP_PORT, LOCAL_PORT).is_ok());
    assert_eq!(last_timeout_ms(), CALL_WAIT_MS, "bind");
    assert!(send_to(UDP_PORT, LOCAL_PORT, [10, 0, 2, 2], 123, &[0u8; 48]).is_ok());
    assert_eq!(last_timeout_ms(), CALL_WAIT_MS, "send");
    assert!(recv_from(UDP_PORT, LOCAL_PORT).is_err(), "nothing queued");
    assert_eq!(last_timeout_ms(), CALL_WAIT_MS, "recv");
    assert!(said().is_empty(), "nothing to say while net.udp answers");
}

#[test]
fn a_call_with_no_answer_fails_and_says_so_once_until_one_is_answered() {
    let _guard = serial();
    answering();
    answer_none(true);
    assert!(bind(UDP_PORT, LOCAL_PORT).is_err());
    assert_eq!(said(), ["[NTP] net.udp bind had no answer in 1000 ms\n"]);
    assert!(bind(UDP_PORT, LOCAL_PORT).is_err());
    assert!(said().is_empty(), "the same op missing in a row is said once");
    assert!(send_to(UDP_PORT, LOCAL_PORT, [10, 0, 2, 2], 123, &[0u8; 48]).is_err());
    assert!(recv_from(UDP_PORT, LOCAL_PORT).is_err());
    assert_eq!(
        said(),
        [
            "[NTP] net.udp send had no answer in 1000 ms\n",
            "[NTP] net.udp recv had no answer in 1000 ms\n"
        ]
    );
    answer_none(false);
    assert!(recv_from(UDP_PORT, LOCAL_PORT).is_err(), "answered again: nothing queued");
    answer_none(true);
    assert!(recv_from(UDP_PORT, LOCAL_PORT).is_err());
    assert_eq!(said(), ["[NTP] net.udp recv had no answer in 1000 ms\n"], "news once more");
    answer_none(false);
}
