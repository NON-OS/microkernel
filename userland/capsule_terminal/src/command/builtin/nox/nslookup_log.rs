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

//! The line a lookup leaves on the debug log as it ends: answered, not sent
//! and why, or the code net.dns gave. Never the name or the address, so a
//! recorded boot shows how a lookup went and nothing of what was asked.

use alloc::vec::Vec;

/// How a lookup ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// net.dns gave an address.
    Answered,
    /// No net.dns on this boot.
    NoService,
    /// The chosen network is not Direct, so it was not sent.
    NotDirect,
    /// No address yet, or no network card, so it was not sent.
    Offline,
    /// net.dns answered with this code.
    Refused(u16),
    /// net.dns did not answer in time.
    NotAnswered,
}

const HEAD: &[u8] = b"[TERM-DNS] lookup ";

/// The line for a lookup that ended `ended`.
pub fn line(ended: Ended) -> Vec<u8> {
    let mut line = Vec::from(HEAD);
    line.extend_from_slice(match ended {
        Ended::Answered => b"answered".as_slice(),
        Ended::NoService => b"not sent: no name service on this boot",
        Ended::NotDirect => b"not sent: the chosen network is not Direct",
        Ended::Offline => b"not sent: no network address",
        Ended::Refused(_) => b"refused by net.dns with code ",
        Ended::NotAnswered => b"not answered by net.dns",
    });
    if let Ended::Refused(code) = ended {
        let mut digits = [0u8; 5];
        let (mut n, mut k) = (code, digits.len());
        loop {
            k -= 1;
            digits[k] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        line.extend_from_slice(&digits[k..]);
    }
    line.push(b'\n');
    line
}
