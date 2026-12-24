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

//! Any bytes as what an Apple trackpad behind MTP sends. The input is the
//! reply that gives the range of the pad (17 bytes), then up to eight reports,
//! each after a byte that says how long it is; the report id is set in
//! three of four so that the walk goes on past it. None panics. A report is
//! kept only when its length, count and ids are whole, by a check written
//! here on the bytes alone. Its samples stay inside the pad, count no more
//! contacts than there are fingers down, and name one that is down.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_hid_decode::apple_pad::{Report, Sample, Surface, Tracker};

/// The ids of the contacts down in a report that is whole, else nothing.
fn model(b: &[u8]) -> Option<Vec<u8>> {
    if b.len() < 38 || (b.len() - 38) % 30 != 0 || b.len() > 38 + 16 * 30 || b[0] != 0x75 {
        return None;
    }
    let count = b[22] as usize;
    if 38 + count * 30 > b.len() {
        return None;
    }
    let mut ids = Vec::new();
    for i in 0..count {
        let f = &b[38 + i * 30..];
        if matches!(f[1], 3 | 4 | 5) && (f[18], f[19]) != (0, 0) {
            if ids.contains(&f[0]) {
                return None;
            }
            ids.push(f[0]);
        }
    }
    Some(ids)
}

fn check(s: &Sample, ids: &[u8], bytes: &[u8]) {
    assert!(s.x as i32 <= s.x_max && s.y as i32 <= s.y_max, "a place past the pad");
    assert_eq!(s.button, bytes[23] & 1 != 0);
    assert_eq!(s.tip, !ids.is_empty());
    assert_eq!(s.contacts == 0, ids.is_empty());
    assert!(s.contacts as usize <= ids.len(), "more contacts than fingers");
    match s.contact_id {
        Some(id) => assert!(ids.iter().any(|&i| u32::from(i) == id), "a finger not down"),
        None => assert!(ids.is_empty()),
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((head, mut rest)) = data.split_first_chunk::<17>() else { return };
    let mut head = *head;
    head[0] = 0xd9;
    let Some(surface) = Surface::parse(&head) else { return };
    let mut pad = Tracker::new(surface);
    for _ in 0..8 {
        let Some((&how, after)) = rest.split_first() else { return };
        let fingers = usize::from(how & 0x1f) * 30;
        let len = (38 + fingers + usize::from(how >> 7)).min(after.len());
        let mut bytes = after[..len].to_vec();
        rest = &after[len..];
        if let (Some(id), true) = (bytes.first_mut(), how & 0x60 != 0) {
            *id = 0x75;
        }
        let (report, ids) = (Report::parse(&bytes), model(&bytes));
        assert_eq!(report.is_some(), ids.is_some(), "kept or refused wrongly");
        if let (Some(report), Some(ids)) = (report, ids) {
            check(&pad.step(&report), &ids, &bytes);
        }
    }
});
