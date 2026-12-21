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

//! Any run of isochronous packets a USB microphone sends and reads a client
//! makes, at any frame size and packet share, through the driver's capture
//! ring mounted by usb_mic_proofs: every read is whole frames, the ring
//! never holds more than its cap, and every byte that came is either read,
//! still held, or counted as lost.

#![no_main]

use libfuzzer_sys::fuzz_target;
use usb_mic_proofs::ring::{Ring, RING_CAP};

fuzz_target!(|data: &[u8]| {
    let Some((h, steps)) = data.split_first_chunk::<3>() else { return };
    let frame = usize::from(h[0] % 8) + 1;
    let share = usize::from(u16::from_le_bytes([h[1], h[2]])) + frame;
    let mut ring = Ring::new(frame).sharing(share);
    let (mut came, mut read, mut lost) = (0u64, 0u64, 0u64);
    for s in steps.chunks(2).take(400) {
        let n = usize::from(s[0]) * 37 + usize::from(*s.get(1).unwrap_or(&0));
        if s[0] & 1 == 0 {
            ring.put_packet(&vec![s[0]; n]);
            came += n as u64;
        } else {
            let (over, got) = ring.take(n);
            assert_eq!(got.len() % frame, 0, "a read is whole frames");
            assert!(got.len() <= n);
            (read, lost) = (read + got.len() as u64, lost + u64::from(over));
        }
    }
    let (over, rest) = ring.take(usize::MAX);
    assert!(rest.len() <= RING_CAP && rest.len() % frame == 0);
    lost += u64::from(over);
    assert_eq!(came, read + lost + rest.len() as u64, "every byte is read, held or counted lost");
});
