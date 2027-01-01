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

//! Any bytes as the scan result a Wi-Fi driver sends the client. Nothing
//! panics; the networks read are the whole entries from the start, each
//! field from its own place, up to the count the driver gave and no further
//! than the first entry that is cut short or names an SSID too long.

#![no_main]

#[path = "../../src/network.rs"]
mod network;
#[path = "../../src/wire.rs"]
mod wire;

use libfuzzer_sys::fuzz_target;
use network::{ScanNetwork, SSID_MAX};
use wire::parse_scan;

fuzz_target!(|data: &[u8]| {
    let mut nets: Vec<ScanNetwork> = Vec::new();
    let got = parse_scan(data, |n| nets.push(n));
    assert_eq!(got, nets.len());
    let count = data.first().copied().map_or(0, usize::from);
    assert!(got <= count);
    let mut rest = data.get(1..).unwrap_or(&[]);
    for n in &nets {
        let (&[signal, flags, len], tail) = rest.split_first_chunk::<3>().unwrap();
        let (ssid, next) = tail.split_at(usize::from(len));
        assert_eq!((n.signal, n.ssid()), (signal, ssid));
        let offers = (n.secured, n.wpa2, n.wpa3);
        assert_eq!(offers, (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0));
        rest = next;
    }
    // Fewer than the count only where the next entry is no whole entry.
    let whole = rest
        .split_first_chunk::<3>()
        .is_some_and(|(h, tail)| usize::from(h[2]) <= SSID_MAX.min(tail.len()));
    assert!(got == count || !whole, "a whole entry left unread");
});
