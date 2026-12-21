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

//! Any bytes as what a camera says: a 16-bit little-endian length, that
//! many bytes of configuration descriptors, a 34-byte probe answer, then
//! payloads, each a length byte and that many bytes. Neither the walk nor
//! the probe read panics; a bound taken is within the heap cap and what the
//! agreed frame size can hold; the assembler, held to that bound or 512
//! bytes, hands out no frame past it and never holds more than twice it.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_uvc::{camera, frame_bound, frame_cap, Assembler, Payload, Probe, CONTROL_LEN_11};

/// The frame cap of the capsule's 16 MiB heap.
const CAP: u64 = frame_cap(16 << 20);
/// The most the assembler is given to hold: small enough that one input,
/// at most 4096 bytes as libFuzzer runs, can carry a frame past it.
const HELD: usize = 512;

fuzz_target!(|data: &[u8]| {
    let Some((len, rest)) = data.split_first_chunk::<2>() else { return };
    let (raw, rest) = rest.split_at((u16::from_le_bytes(*len) as usize).min(rest.len()));
    let cam = camera(raw);
    let (probe, mut stream) = rest.split_at(CONTROL_LEN_11.min(rest.len()));
    let agreed = Probe::read(probe);
    let mut max = HELD;
    if let (Some(cam), Some(p)) = (cam.as_ref(), agreed) {
        if let Ok(bound) = frame_bound(cam, &p, CAP) {
            assert!(u64::from(bound) <= CAP);
            let f = cam.formats.iter().find(|f| f.index == p.format);
            let fr = f.and_then(|f| f.frames.iter().find(|x| x.index == p.frame));
            assert!(fr.is_some(), "a bound for a frame the camera never described");
            if let Some(fr) = fr {
                assert!(u64::from(bound) <= u64::from(fr.width) * u64::from(fr.height) * 4);
            }
            max = (bound as usize).min(HELD);
        }
    }
    let mut asm = Assembler::new(max);
    while let Some((&n, more)) = stream.split_first() {
        let (payload, next) = more.split_at((n as usize).min(more.len()));
        if let Payload::Frame = asm.push(payload) {
            assert!(asm.frame().len() <= max);
        }
        assert!(asm.held() <= 2 * max);
        stream = next;
    }
});
