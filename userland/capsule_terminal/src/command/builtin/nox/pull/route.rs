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

//! Which way a pull goes, from the default network alone, pure so the rule
//! is held on the host (terminal_host_proofs nox_pull_host). On Direct it
//! goes as it always has, to an address resolved here. On any other default
//! it goes through Tor, as an install's download does
//! (nonos_route_link install_route): an exit there resolves the name and
//! makes the connection, so neither the lookup nor the connection names this
//! machine. With net.anon not running there is no way, said as such, and
//! nothing is sent: a pull never falls back to Direct.

/// The way a pull goes: Direct, or net.anon at this port.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Direct,
    Anon(u32),
}

pub const ANON_DOWN: &str = "Tor, which carries a pull off Direct, is not running yet";

/// `direct` is whether the default network is Direct; `anon` is net.anon's
/// port, 0 when it has not registered.
pub fn way(direct: bool, anon: u32) -> Result<Way, &'static str> {
    if direct {
        return Ok(Way::Direct);
    }
    match anon {
        0 => Err(ANON_DOWN),
        port => Ok(Way::Anon(port)),
    }
}

/// The host a tunnel is opened to: the Host header's name without its port.
pub fn name_of(host: &[u8]) -> &[u8] {
    match host.iter().position(|&b| b == b':') {
        Some(i) => &host[..i],
        None => host,
    }
}
