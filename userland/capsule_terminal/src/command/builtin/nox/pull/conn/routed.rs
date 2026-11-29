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

//! A pull's connection through net.anon: a `RouteStream` behind the same
//! send, receive and state calls the fetch code makes on net.tcp, so the
//! HTTP above it is one code for both routes.

use alloc::vec::Vec;
use core::cell::RefCell;

use nonos_route_link::{Route, RouteStream};

use super::connect::Rx;

/// How long one receive waits for the first byte. The fetch gives up after
/// 64 empty receives in a row (fetch.rs EMPTY_BUDGET), so a stream that
/// sends nothing for about 16 s is a stall, past the latency of a circuit.
const WAIT_MS: u64 = 250;
const CHUNK: usize = 1524;

/// The state the fetch reads as "the far end has closed" (fetch.rs
/// CLOSE_WAIT), and one below it for a stream still open.
const CLOSED: u8 = 4;
const OPEN: u8 = 3;

pub struct Routed(RefCell<RouteStream>);

impl Routed {
    /// `host` is the Host header; the tunnel is opened to its name.
    pub(super) fn open(anon: u32, host: &[u8], port: u16) -> Option<Routed> {
        let host = core::str::from_utf8(super::super::route::name_of(host)).ok()?;
        RouteStream::connect(Route::Anon(anon), host, port).ok().map(|s| Routed(RefCell::new(s)))
    }

    pub(super) fn send(&self, data: &[u8]) -> bool {
        self.0.borrow_mut().write_all(data).is_ok()
    }

    pub(super) fn recv(&self, out: &mut Vec<u8>) -> Rx {
        let mut buf = [0u8; CHUNK];
        match self.0.borrow_mut().read_wait(&mut buf, WAIT_MS) {
            Ok(0) => Rx::Empty,
            Ok(n) => {
                out.extend_from_slice(&buf[..n]);
                Rx::Data
            }
            Err(_) => Rx::Gone,
        }
    }

    pub(super) fn state(&self) -> u8 {
        if self.0.borrow().ended() {
            CLOSED
        } else {
            OPEN
        }
    }
}
