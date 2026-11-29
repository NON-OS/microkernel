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

//! Streams opened on the exit network (exit_net.rs), each with the isolation
//! key of its caller (circuit/isolation.rs).

use crate::circuit::Isolation;
use crate::manager::{open_stream, SendError};

use super::exit_net::Net;

impl Net {
    /// Open a stream to `port` as caller 7, an install or not, or the refusal.
    pub fn open(&mut self, port: u16, install: bool) -> Result<u16, &'static str> {
        self.open_for(port, install, 7)
    }

    /// As `open`, for the SOCKS caller `caller`, isolated by its pid.
    pub fn open_for(&mut self, port: u16, install: bool, caller: u32) -> Result<u16, &'static str> {
        self.open_with(port, install, Isolation::of_pid(caller))
    }

    /// Fill the table with CIRCUIT_MAX open web circuits; their ids.
    pub fn fill(&mut self) -> std::vec::Vec<u32> {
        (0..crate::protocol::CIRCUIT_MAX).map(|i| self.circuit([0, 3, 4][i % 3])).collect()
    }

    /// As `open`, with the isolation key `iso`.
    pub fn open_with(
        &mut self,
        port: u16,
        install: bool,
        iso: Isolation,
    ) -> Result<u16, &'static str> {
        let host = b"node.example";
        open_stream(&mut self.state, host, port, self.now, 7, install, iso).map_err(|e| match e {
            SendError::NoCircuit => "no circuit",
            SendError::NoExit => "no exit",
            _ => "other",
        })
    }
}
