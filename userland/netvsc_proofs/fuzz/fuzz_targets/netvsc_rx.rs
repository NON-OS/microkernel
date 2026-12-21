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

//! Any bytes as a message the Hyper-V host puts in the netvsc receive
//! buffer, through the driver's own source mounted by netvsc_proofs: a
//! frame or an information buffer lies inside the message as its own
//! length holds it, a frame is never empty, and a frame the driver sends
//! with its packet header reads back as the same frame.

#![no_main]

use libfuzzer_sys::fuzz_target;
use netvsc_proofs::rndis::{packet_header, read, Received};

fn message(m: &[u8]) {
    let Some(r) = read(m) else { return };
    let own = m.get(4..8).map_or(0, |w| u32::from_le_bytes(w.try_into().unwrap()) as usize);
    let held = own.min(m.len());
    match r {
        Received::Frame(at, n) => {
            assert!(n > 0 && at + n <= held, "a frame lies inside its message");
        }
        Received::Reply { info: (at, n), .. } => {
            assert!(at + n <= held, "an information buffer lies inside its message");
        }
        Received::Link(_) | Received::Other => {}
    }
}

fn round(frame: &[u8]) {
    let mut m = packet_header(frame.len()).to_vec();
    let head = m.len();
    m.extend_from_slice(frame);
    assert_eq!(read(&m), Some(Received::Frame(head, frame.len())), "a sent frame reads back");
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, b)) = data.split_first() else { return };
    if pick & 1 == 0 {
        message(b);
    } else if !b.is_empty() {
        round(b);
    }
});
