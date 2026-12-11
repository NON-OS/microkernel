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
//! What a tunnelled stream shows its caller, from what it holds: the rules
//! The tunnels this service holds, one per stream socket connected off
//! Direct, each on its own named stream of its proxy.

extern crate alloc;

use alloc::vec::Vec;

use nonos_route_link::{RouteOpening, RouteStream};
use spin::Mutex;

use super::rules::{wait_for, Phase};
use crate::sockets::SocketKey;

/// The connect the opening of a tunnel still owes its answer to: the kernel id
/// for that call, so the answer reaches it and never a later call.
#[derive(Clone, Copy)]
pub struct Owed {
    pub ipc: u64,
    pub op: u16,
    pub request_id: u32,
}

pub enum Link {
    Opening(RouteOpening),
    Open(RouteStream),
    /// Ended or broken: the proxy holds nothing more for it.
    Done,
}

pub struct Entry {
    pub key: SocketKey,
    pub stream: u32,
    pub link: Link,
    pub phase: Phase,
    /// The blocking connect waiting on the opening; None for a non-blocking
    /// one, which learns it is open by polling.
    pub owed: Option<Owed>,
    pub inbound: Vec<u8>,
    pub outbound: Vec<u8>,
    /// When the proxy is next asked whether anything has come.
    pub next_ask_ms: i64,
    /// The readiness last told to a watcher.
    pub told: u8,
    /// Sends that found no room, in the order they came, each with the call
    /// it answers once its bytes fit behind what is still to go.
    pub held: Vec<(Owed, Vec<u8>)>,
}

pub static TUNNELS: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

/// How soon the loop must come back to its tunnels: at once while one is
/// opening or has bytes to carry out, at the idle gap while one is open and
/// quiet, and not at all with none open.
pub fn wait_ms() -> Option<u64> {
    let list = TUNNELS.lock();
    let busy = list.iter().any(|e| e.phase == Phase::Opening || !e.outbound.is_empty());
    let open = list.iter().any(|e| e.phase == Phase::Open);
    wait_for(busy, open)
}

/// Run `f` on the tunnel of `key`, if it has one.
pub fn with<R>(key: SocketKey, f: impl FnOnce(&mut Entry) -> R) -> Option<R> {
    TUNNELS.lock().iter_mut().find(|e| e.key == key).map(f)
}
