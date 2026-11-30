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

//! The lab segment's hardware addresses, and the ARP net.raw speaks there.
//! A send to a host whose address is not known asks for it and is told to
//! come back (E_AGAIN); a reply heard fills it in. net.raw answers ARP for
//! the lab card's own address, so the hosts it probes can answer. Pure:
//! net_raw_proofs mounts this file.

mod frames;
mod heard;

pub use frames::{arp_frame, ipv4_frame};
pub use heard::{hear, Heard};

/// Hosts remembered at once, and for how long.
pub const MAX: usize = 32;
pub const TTL_MS: u64 = 60_000;
pub const BROADCAST: [u8; 6] = [0xFF; 6];

/// A host heard: its address, its hardware address, and when.
type Entry = ([u8; 4], [u8; 6], u64);

#[derive(Clone, Copy, Debug, Default)]
pub struct Neighbours {
    known: [Option<Entry>; MAX],
}

impl Neighbours {
    /// `ip`'s hardware address, if heard within TTL_MS.
    pub fn lookup(&self, ip: [u8; 4], now: u64) -> Option<[u8; 6]> {
        self.known
            .iter()
            .flatten()
            .find(|(i, _, at)| *i == ip && now.saturating_sub(*at) < TTL_MS)
            .map(|e| e.1)
    }

    /// Remember `ip` at `mac`, over its old entry, a stale one or the oldest.
    pub fn learn(&mut self, ip: [u8; 4], mac: [u8; 6], now: u64) {
        let slot = self
            .known
            .iter()
            .position(|e| e.is_some_and(|(i, _, _)| i == ip))
            .or_else(|| {
                self.known
                    .iter()
                    .position(|e| e.is_none_or(|(_, _, at)| now.saturating_sub(at) >= TTL_MS))
            })
            .unwrap_or_else(|| {
                let oldest =
                    self.known.iter().enumerate().min_by_key(|(_, e)| e.map_or(0, |x| x.2));
                oldest.map_or(0, |(i, _)| i)
            });
        self.known[slot] = Some((ip, mac, now));
    }
}
