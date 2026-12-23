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

//! `run` finds net.udp and binds local port 50123; `wait` retries it, yielding
//! between tries, until it succeeds.

use nonos_libc::slice::service::service_lookup_into;

use crate::state::{set_udp_port, LOCAL_PORT};
use crate::udp_client;

const UDP_NAME: &str = "net.udp";
/// How long to wait before asking for net.udp again.
const RETRY_MS: u64 = 250;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SetupError {
    UdpMissing,
    BindFailed,
}

pub fn run() -> Result<(), SetupError> {
    let mut port = 0u32;
    let mut pid = 0u32;
    let rc = service_lookup_into(UDP_NAME.as_ref(), Some(&mut port), Some(&mut pid));
    if rc != 0 || port == 0 {
        return Err(SetupError::UdpMissing);
    }
    udp_client::bind(port, LOCAL_PORT).map_err(|_| SetupError::BindFailed)?;
    set_udp_port(port);
    Ok(())
}

/// Retries setup, parked between tries, until the UDP port is bound.
pub fn wait() {
    loop {
        if run().is_ok() {
            return;
        }
        crate::util::sleep_ms(RETRY_MS);
    }
}
