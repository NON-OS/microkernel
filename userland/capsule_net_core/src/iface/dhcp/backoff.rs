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

//! How long the DHCP client waits between DISCOVERs while no server
//! answers. smoltcp asks again every ten seconds for as long as it is left
//! unanswered, with no server on the network or one gone away, the same
//! frame six times a minute for hours. The wait doubles the longer no lease
//! comes, from ten seconds to twenty, forty and a minute at most, and is
//! said on the log each time it grows; a lease, or another link, starts it
//! at ten seconds again. Kept free of net.core's state so the host proofs
//! drive it over smoltcp unchanged.

use smoltcp::socket::dhcpv4::Socket;
use smoltcp::time::Duration;

/// The wait, in seconds, after `waited_ms` without a lease: each step holds
/// for three asks before the wait doubles.
pub fn discover_secs(waited_ms: i64) -> u64 {
    match waited_ms {
        ..=29_999 => 10,
        30_000..=89_999 => 20,
        90_000..=209_999 => 40,
        _ => 60,
    }
}

/// The wait last said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Backoff {
    secs: u64,
}

impl Default for Backoff {
    fn default() -> Self {
        Self::new()
    }
}

impl Backoff {
    /// What a client starts with: smoltcp's own ten seconds.
    pub const fn new() -> Self {
        Self { secs: 10 }
    }

    /// The wait now, if it is not the one last said:
    /// `waited_ms` is how long the link has gone without a lease, `None`
    /// with no link bound.
    pub fn step(&mut self, waited_ms: Option<i64>) -> Option<u64> {
        let want = waited_ms.map_or(10, discover_secs);
        if want == self.secs {
            return None;
        }
        self.secs = want;
        Some(want)
    }
}

/// Give `socket` the wait of `secs` between DISCOVERs.
pub fn apply(socket: &mut Socket<'_>, secs: u64) {
    let mut config = socket.get_retry_config();
    config.discover_timeout = Duration::from_secs(secs);
    socket.set_retry_config(config);
}

/// What is said when the wait grows to `secs`, or `None` when it falls
/// back to ten seconds, which a lease or a new link already says.
pub fn line(secs: u64) -> Option<[u8; 55]> {
    if secs <= 10 {
        return None;
    }
    let mut line = *b"[NET-CORE] dhcp: no server answered; asking every 00 s\n";
    let at = line.len() - 5;
    line[at] = b'0' + (secs / 10 % 10) as u8;
    line[at + 1] = b'0' + (secs % 10) as u8;
    Some(line)
}
