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

//! The open streams on a circuit, and the ids they hold.

extern crate alloc;

use alloc::vec::Vec;

use crate::circuit::window::STREAM_START;
use crate::circuit::Isolation;

use super::stage::StreamStage;

pub struct Stream {
    pub id: u16,
    pub stage: StreamStage,
    /// Which circuit carries it, by circuit id.
    pub circuit: u32,
    /// The pid that opened it, or `owned::FRONT` for the SOCKS front.
    pub owner: u32,
    /// For the stream of an install, the pid of the SOCKS caller it was opened
    /// for, so the other streams of that caller take other circuits
    /// (manager/spread_rule.rs); 0 for any other stream.
    pub caller: u32,
    /// Which circuits it may ride (circuit/isolation.rs). Set by whoever
    /// opens the stream, from the pid the kernel gave the request.
    pub isolation: Isolation,
    /// Bytes the far end has not yet been asked to read.
    pub inbound: Vec<u8>,
    /// Cells the client may still send before the far end grants more.
    pub package_window: i32,
    /// Cells that may still arrive before the client owes a SENDME.
    pub deliver_window: i32,
    /// Cells delivered since the last SENDME on this stream.
    pub delivered_since: i32,
    /// The open, kept until CONNECTED so it can go to another exit.
    pub held: Option<super::held::Held>,
    /// The front of `inbound` the last read copied out, dropped only once
    /// its answer reached the reader (handed.rs).
    pub handed: usize,
}

impl Stream {
    pub fn new(id: u16, circuit: u32) -> Self {
        Self {
            id,
            stage: StreamStage::Opening,
            circuit,
            owner: 0,
            caller: 0,
            isolation: Isolation::of_pid(0),
            inbound: Vec::new(),
            package_window: STREAM_START,
            deliver_window: STREAM_START,
            delivered_since: 0,
            held: None,
            handed: 0,
        }
    }
}

/// The END reason a stream gets when its circuit is torn down (tor-spec 6.3).
pub const REASON_DESTROY: u8 = 5;
