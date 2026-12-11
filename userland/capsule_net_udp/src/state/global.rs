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

//! `STATE`: the net.ip port, the cached local address and the bind table.

use core::sync::atomic::{AtomicU32, Ordering};
use spin::Mutex;

use super::table::BindTable;

pub struct State {
    pub ip_service_port: AtomicU32,
    pub local_ipv4: Mutex<[u8; 4]>,
    pub binds: Mutex<BindTable>,
}

impl State {
    pub const fn new() -> Self {
        Self {
            ip_service_port: AtomicU32::new(0),
            local_ipv4: Mutex::new([0; 4]),
            binds: Mutex::new(BindTable::new()),
        }
    }

    pub fn ip_port(&self) -> u32 {
        self.ip_service_port.load(Ordering::Acquire)
    }
}

pub static STATE: State = State::new();
