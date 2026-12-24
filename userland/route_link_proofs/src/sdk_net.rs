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

//! The SDK's net module as its way.rs sees it: `super::Route` is the route
//! client's own, here this crate's include of pick.rs.

pub use crate::pick::Route;

#[path = "../../sdk/nonos_std/src/net/way.rs"]
pub mod way;

/// The SDK's net.sockets frame (proto/wire.rs, as it ships): the ops, the
/// header and the timeout each call is given.
#[path = "../../sdk/nonos_std/src/net/proto"]
pub mod proto {
    mod wire;

    use crate::bounds::OPEN_MS;

    pub const OPS: [u16; 9] = [
        wire::OP_SOCKET,
        wire::OP_BIND,
        wire::OP_LISTEN,
        wire::OP_ACCEPT,
        wire::OP_CONNECT,
        wire::OP_SEND,
        wire::OP_RECV,
        wire::OP_CLOSE,
        wire::OP_CONNECT_HOST,
    ];
    pub const CONNECTS: [u16; 2] = [wire::OP_CONNECT, wire::OP_CONNECT_HOST];
    pub const CONNECT_WAIT_MS: u64 = wire::CONNECT_WAIT_MS;
    pub const BODY_OFF: usize = wire::BODY_OFF;

    /// The call timeout the client gives `op`.
    pub fn wait_ms(op: u16) -> u64 {
        wire::wait_ms(op)
    }

    /// A request frame of `op`, as the client writes one.
    pub fn frame(op: u16, body: &[u8]) -> alloc::vec::Vec<u8> {
        wire::frame(op, body)
    }

    /// The errno a reply carries.
    pub fn errno(buf: &[u8]) -> u16 {
        wire::errno(buf)
    }
}
