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

//! A bound lease's line, pure, so dhcp_proofs holds every byte of it:
//!
//!   [DHCP] lease /24, with a gateway, from a named server
//!
//! A boot reads receive off it: a lease binds only once the server's offer
//! and ack both came in through the card. It says what the lease holds,
//! never an address: the log keeps no place of this machine on a network.

/// The longest line, newline included.
pub const LINE_MAX: usize = "[DHCP] lease /32, with no gateway, from an unnamed server\n".len();

fn push(out: &mut [u8; LINE_MAX], len: &mut usize, bytes: &[u8]) {
    for &b in bytes {
        if *len < LINE_MAX {
            out[*len] = b;
            *len += 1;
        }
    }
}

fn dec(out: &mut [u8; LINE_MAX], len: &mut usize, v: u8) {
    let digits = [v / 100, v / 10 % 10, v % 10];
    let first = digits.iter().position(|&d| d != 0).unwrap_or(2);
    for &d in &digits[first..] {
        push(out, len, &[b'0' + d]);
    }
}

/// The line, newline included, and its length: the prefix of the lease,
/// whether it named a `gateway`, and whether the `server` that gave it
/// named itself.
pub fn lease_line(prefix: u8, gateway: bool, server: bool) -> ([u8; LINE_MAX], usize) {
    let (mut out, mut len) = ([0u8; LINE_MAX], 0);
    push(&mut out, &mut len, b"[DHCP] lease /");
    dec(&mut out, &mut len, prefix);
    push(&mut out, &mut len, if gateway { b", with a gateway" } else { b", with no gateway" });
    push(
        &mut out,
        &mut len,
        if server { b", from a named server" } else { b", from an unnamed server" },
    );
    push(&mut out, &mut len, b"\n");
    (out, len)
}
