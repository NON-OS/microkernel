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

//! Any bytes as what a paired Bluetooth HID peripheral sends: a Report Map
//! and then a report. Nothing panics. Every field the map lays out lies inside
//! its report; the keys a report holds are at most HELD_MAX; and the LED
//! report built for any lock state is the length the map gives it. The first
//! two bytes name how much of the rest is the map, so a report follows a map
//! of any length.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_bt_hogp::report::map::{held, leds, parse, pointer, Dir, HELD_MAX, MAP_MAX};

fuzz_target!(|data: &[u8]| {
    let Some((len, rest)) = data.split_first_chunk::<2>() else { return };
    let cut = usize::from(u16::from_le_bytes(*len)) % (MAP_MAX + 2);
    let (map, value) = rest.split_at(cut.min(rest.len()));
    let Ok(layout) = parse(map) else { return };
    for f in &layout.fields {
        let octets = layout.octets(f.dir, f.id).expect("a field of a report the map does not have");
        let end = u64::from(f.bit) + u64::from(f.size) * u64::from(f.count);
        assert!(end <= octets as u64 * 8, "a field past its report");
    }
    let ids: Vec<u8> = layout.ids(Dir::Input).collect();
    for &id in &ids {
        if let Some(keys) = held(&layout, id, value) {
            assert!(keys.len() <= HELD_MAX, "more keys held than a report may name");
        }
        let _ = pointer(&layout, id, value);
    }
    for id in layout.ids(Dir::Output).collect::<Vec<_>>() {
        let locks = value.first().copied().unwrap_or(0);
        if let Some(out) = leds(&layout, id, locks) {
            assert_eq!(Some(out.len()), layout.octets(Dir::Output, id));
        }
    }
});
