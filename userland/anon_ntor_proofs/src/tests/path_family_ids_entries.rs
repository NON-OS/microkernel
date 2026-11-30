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

//! The two relays' consensus entries, read from the lines as served.

use super::ENTRIES;
use crate::directory::consensus::Entry;
use crate::directory::{args, decimal, decode, ipv4, lines};
use alloc::vec::Vec;

pub(super) fn entries() -> Vec<Entry> {
    let mut out = Vec::new();
    for line in lines(ENTRIES.as_bytes()) {
        let parts: Vec<&[u8]> = args(line.rest).collect();
        match line.keyword {
            b"r" => {
                out.push(Entry {
                    rsa_identity: decode(parts[1]).expect("identity").try_into().expect("20"),
                    address: ipv4(parts[4]).expect("address"),
                    or_port: decimal(parts[5]).expect("port") as u16,
                    ..Entry::default()
                });
            }
            b"m" => {
                let digest = decode(parts[0]).expect("digest");
                out.last_mut().expect("r first").microdesc_digest = digest.try_into().expect("32");
            }
            b"s" => {
                let flags = out.last_mut().expect("r first");
                for flag in &parts {
                    match *flag {
                        b"Running" => flags.flags.running = true,
                        b"Valid" => flags.flags.valid = true,
                        b"Fast" => flags.flags.fast = true,
                        b"Stable" => flags.flags.stable = true,
                        b"Guard" => flags.flags.guard = true,
                        b"Exit" => flags.flags.exit = true,
                        _ => {}
                    }
                }
            }
            b"w" => out.last_mut().expect("r first").weight = 1000,
            _ => {}
        }
    }
    out
}
