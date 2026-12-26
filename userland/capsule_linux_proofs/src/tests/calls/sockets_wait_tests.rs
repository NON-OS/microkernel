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

//! A mirror fetch's connect waits as long as net.sockets may take to answer
//! it. Before, it was called with a timeout of zero, which the kernel ends
//! at five seconds, while a mixnet socket is answered once its tunnel opens,
//! within OPEN_MS: a slow tunnel read as a refused mirror.

use crate::linux::net::sockets::ops::{
    wait_ms, CONNECT_WAIT_MS, OP_CLOSE, OP_CONNECT_HOST, OP_RECV, OP_SEND, OP_SOCKET,
};
use crate::linux::net::OPEN_MS;

/// The kernel's wait for a call given a timeout of zero.
const KERNEL_DEFAULT_MS: u64 = 5000;

#[test]
fn a_connect_outwaits_a_tunnel_opening() {
    assert!(CONNECT_WAIT_MS > OPEN_MS as u64);
    const { assert!(CONNECT_WAIT_MS > KERNEL_DEFAULT_MS) };
    assert_eq!(wait_ms(OP_CONNECT_HOST), CONNECT_WAIT_MS);
}

#[test]
fn other_calls_keep_the_default() {
    for op in [OP_SOCKET, OP_SEND, OP_RECV, OP_CLOSE] {
        assert_eq!(wait_ms(op), 0, "op {op}");
    }
}
