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

//! An app's connect waits as long as net.sockets may take to answer it.
//! Before, every call of the SDK's socket client passed a timeout of zero,
//! which the kernel ends at five seconds, while net.sockets answers a
//! connect after the handshake (up to eight) or, off Direct, once the
//! tunnel opens (up to OPEN_MS): a slow connect read as failed in the app
//! and went on as an open stream in net.sockets.

use crate::bounds::OPEN_MS;
use crate::sdk_net::proto::{errno, frame, wait_ms, BODY_OFF, CONNECTS, CONNECT_WAIT_MS, OPS};

/// The kernel's wait for a call given a timeout of zero.
const KERNEL_DEFAULT_MS: u64 = 5000;

const PENDING: &str =
    include_str!("../../capsule_net_sockets/src/server/handlers/connect/pending/start.rs");

/// The handshake deadline net.sockets keeps, read from its source.
fn handshake_ms() -> u64 {
    let line = PENDING
        .lines()
        .find(|l| l.starts_with("const DEADLINE_MS: i64 = "))
        .expect("the handshake deadline");
    let value = line.trim_start_matches("const DEADLINE_MS: i64 = ").trim_end_matches(';');
    value.replace('_', "").parse().expect("a number")
}

#[test]
fn a_connect_outwaits_the_handshake() {
    assert!(CONNECT_WAIT_MS > handshake_ms());
    assert!(CONNECT_WAIT_MS > OPEN_MS as u64);
    const { assert!(CONNECT_WAIT_MS > KERNEL_DEFAULT_MS) };
    for op in CONNECTS {
        assert_eq!(wait_ms(op), CONNECT_WAIT_MS, "op {op}");
    }
}

#[test]
fn other_calls_keep_the_default() {
    for op in OPS.into_iter().filter(|op| !CONNECTS.contains(op)) {
        assert_eq!(wait_ms(op), 0, "op {op}");
    }
}

#[test]
fn the_frame_is_unchanged() {
    let f = frame(CONNECTS[0], &[1, 2, 3]);
    assert_eq!(f.len(), BODY_OFF + 3);
    assert_eq!(&f[6..8], &CONNECTS[0].to_le_bytes());
    let mut reply = f.clone();
    reply[8..10].copy_from_slice(&7u16.to_le_bytes());
    assert_eq!(errno(&reply), 7);
}
