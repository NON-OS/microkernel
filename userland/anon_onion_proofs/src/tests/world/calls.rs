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

//! Streams opened on the simulated network, and its log.

use std::vec::Vec;

use crate::circuit::Isolation;
use crate::manager::{open_stream, SendError};

use super::Net;

impl Net {
    /// Open a stream as caller 7, the stream id or the refusal named.
    pub fn open(&mut self, host: &[u8], port: u16) -> Result<u16, &'static str> {
        self.open_as(host, port, Isolation::of_pid(7))
    }

    /// As `open`, with the isolation key `iso` (circuit/isolation.rs).
    pub fn open_as(&mut self, host: &[u8], port: u16, iso: Isolation) -> Result<u16, &'static str> {
        open_stream(&mut self.state, host, port, self.now, 7, false, iso).map_err(|e| match e {
            SendError::BadOnion => "bad onion",
            SendError::TableFull => "table full",
            SendError::NoCircuit => "no circuit",
            SendError::NoExit => "no exit",
            _ => "other",
        })
    }

    pub fn log(&self) -> Vec<std::string::String> {
        nonos_libc::take_log()
    }
}
