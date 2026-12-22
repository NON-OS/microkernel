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

//! Any bytes as an audio file the library scan lists, its head cut anywhere
//! and its tail read or not: the tag reader never panics, a cover it finds
//! lies inside the head and has bytes, a field it keeps is never empty, and
//! a second read gives the same tags.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

#[path = "../../src/library/tags/mod.rs"]
mod tags;

fuzz_target!(|data: &[u8]| {
    // The first byte says where the head the scan read ends, whether the
    // tail was read and whether the file opens with an ID3 v2.2 to v2.4
    // header, so the walk is reached without guessing the magic first.
    let Some((&cut, rest)) = data.split_first() else { return };
    let tagged: Vec<u8>;
    let file = match rest.split_first() {
        Some((&v, more)) if cut & 2 != 0 => {
            tagged = [b"ID3".as_slice(), &[2 + v % 3], more].concat();
            &tagged[..]
        }
        _ => rest,
    };
    let head = &file[..file.len().min(usize::from(cut) * 64 + 10)];
    let tail = (cut & 1 == 1).then(|| &file[file.len().saturating_sub(128)..]);
    let t = tags::read_tags(head, tail);
    if let Some(c) = t.cover {
        let end = c.at.checked_add(c.len).expect("the cover end fits");
        assert!(end <= head.len(), "the cover lies inside the head");
        assert!(c.len > 0, "a cover has bytes");
    }
    for s in [&t.title, &t.artist, &t.album, &t.album_artist].into_iter().flatten() {
        assert!(!s.is_empty(), "an empty field is no field");
    }
    let again = tags::read_tags(head, tail);
    assert!(again.cover == t.cover && again.title == t.title && again.track == t.track);
});
