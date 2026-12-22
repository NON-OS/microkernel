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

//! Any bytes as the RTL8852BE firmware file and the chip's cut, through
//! the driver's own `fw` mounted by rtl8852_proofs, often built whole by
//! `fw_file_model` and then perhaps changed by an octet. Nothing panics.
//! A suit chosen lies inside the file, is of the normal type or its CE
//! form, is for a cut at or below the chip's, and is the highest such
//! cut the container lists; a header read has one to MAX_SECTIONS
//! sections that run on from the header without a gap, inside the suit.

#![no_main]

mod fw_file_model;

use libfuzzer_sys::fuzz_target;
use rtl8852_proofs::fw::header::MAX_SECTIONS;
use rtl8852_proofs::fw::mfw::{entry, select, MFW_SIG, TYPE_NORMAL, TYPE_NORMAL_CE};
use rtl8852_proofs::fw::prepare;

fn within(outer: &[u8], inner: &[u8]) -> bool {
    let (o, i) = (outer.as_ptr() as usize, inner.as_ptr() as usize);
    i >= o && i + inner.len() <= o + outer.len()
}

fuzz_target!(|data: &[u8]| {
    let Some((&[how, cv, at, to], rest)) = data.split_first_chunk::<4>() else { return };
    let mut file = match how & 3 {
        0 => rest.to_vec(),
        1 => rest.first_chunk::<16>().map_or_else(Vec::new, fw_file_model::suit),
        _ => {
            let suits: Vec<Vec<u8>> = rest
                .chunks_exact(16)
                .take(3)
                .map(|c| fw_file_model::suit(c.try_into().unwrap()))
                .collect();
            fw_file_model::container(&suits, rest.get(48..51).unwrap_or(&[1, 5, 9]))
        }
    };
    if how & 4 != 0 && !file.is_empty() {
        let i = usize::from(u16::from_le_bytes([at, how])) % file.len();
        file[i] = to;
    }
    let cv = cv & 7;

    for kind in [TYPE_NORMAL, TYPE_NORMAL_CE] {
        let Some(s) = select(&file, kind, cv) else { continue };
        assert!(s.size > 0 && s.offset + s.size <= file.len(), "a suit past the file");
        if file[0] != MFW_SIG {
            assert_eq!((s.offset, s.size, kind), (0, file.len(), TYPE_NORMAL));
            continue;
        }
        assert!(s.kind == kind && s.cv <= cv);
        let listed = (0..usize::from(file[1])).filter_map(|i| entry(&file, i));
        let best = listed.filter(|e| e.kind == kind && e.cv <= cv).map(|e| e.cv).max();
        assert_eq!(Some(s.cv), best, "not the highest cut the file lists");
    }

    let Ok((suit, hdr)) = prepare(&file, cv) else { return };
    assert!(within(&file, suit));
    assert!((1..=MAX_SECTIONS).contains(&hdr.count));
    assert_eq!(hdr.sent_len, 32 + 16 * hdr.count);
    let secs = &hdr.sections[..hdr.count];
    assert!(secs[0].offset >= hdr.sent_len, "a section inside the header");
    for w in secs.windows(2) {
        assert_eq!(w[0].offset + w[0].len, w[1].offset, "a gap between sections");
    }
    let last = secs[hdr.count - 1];
    assert!(last.offset + last.len <= suit.len(), "a section past the suit");
});
