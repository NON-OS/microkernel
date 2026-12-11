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

//! `run` looks up the net.tcp service port and stores it; `tcp_port` reads it back.

use core::sync::atomic::{AtomicU32, Ordering};
use nonos_libc::slice::service::service_lookup_into;

static TCP_PORT: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SetupError {
    TcpMissing,
}

pub fn run() -> Result<(), SetupError> {
    let port = lookup(b"net.tcp")?;
    TCP_PORT.store(port, Ordering::Release);
    Ok(())
}

pub fn tcp_port() -> u32 {
    TCP_PORT.load(Ordering::Acquire)
}

fn lookup(name: &[u8]) -> Result<u32, SetupError> {
    let mut port = 0u32;
    let mut pid = 0u32;
    if service_lookup_into(&name, Some(&mut port), Some(&mut pid)) != 0 || port == 0 {
        return Err(SetupError::TcpMissing);
    }
    Ok(port)
}
