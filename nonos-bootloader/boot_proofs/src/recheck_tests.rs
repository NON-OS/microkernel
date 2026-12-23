// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The kernel that runs is byte for byte the file that was checked.

#[path = "../../src/loader/image/recheck.rs"]
mod recheck;

use recheck::{is_what_was_checked, Part};

/// A file of a header, text, a gap, data and a tail, with its hash.
fn file() -> (Vec<u8>, [u8; 32]) {
    let f: Vec<u8> = (0..5000u32).map(|i| (i * 7 + 1) as u8 | 1).collect();
    let h = *blake3::hash(&f).as_bytes();
    (f, h)
}

struct Loaded {
    text: Vec<u8>,
    data: Vec<u8>,
    bss: Vec<u8>,
}

fn load(f: &[u8]) -> Loaded {
    Loaded { text: f[64..2048].to_vec(), data: f[3000..4000].to_vec(), bss: vec![0; 512] }
}

fn parts(l: &Loaded) -> [Part<'_>; 3] {
    [
        // In the order of memory, which need not be that of the file.
        Part { offset: 3000, loaded: &l.data, rest: &l.bss },
        Part { offset: 64, loaded: &l.text, rest: &[] },
        Part { offset: 4000, loaded: &[], rest: &l.bss },
    ]
}

#[test]
fn a_kernel_loaded_from_the_checked_file_runs() {
    let (f, h) = file();
    assert!(is_what_was_checked(&f, &parts(&load(&f)), &h));
}

#[test]
fn one_changed_bit_anywhere_is_seen() {
    let (f, h) = file();
    for at in [0, 63, 2048, 2999, 4000, 4999] {
        let mut g = f.clone();
        g[at] ^= 1;
        assert!(!is_what_was_checked(&g, &parts(&load(&g)), &h), "file {at}");
    }
    for at in [0, 983] {
        let mut l = load(&f);
        l.text[at] ^= 0x80;
        assert!(!is_what_was_checked(&f, &parts(&l), &h), "text {at}");
        let mut l = load(&f);
        l.data[at] ^= 1;
        assert!(!is_what_was_checked(&f, &parts(&l), &h), "data {at}");
    }
    let mut l = load(&f);
    l.bss[511] = 1;
    assert!(!is_what_was_checked(&f, &parts(&l), &h), "the zeroed rest");
}

#[test]
fn the_loaded_bytes_count_and_not_the_file_behind_them() {
    // The file changed under a segment after it was copied: the copy is good.
    let (f, h) = file();
    let l = load(&f);
    let mut g = f.clone();
    g[100] ^= 1;
    assert!(is_what_was_checked(&g, &parts(&l), &h));
}

#[test]
fn a_shape_it_cannot_answer_for_is_refused() {
    let (f, h) = file();
    assert!(!is_what_was_checked(&f, &[], &h), "nothing loaded");
    let twice = Part { offset: 64, loaded: &f[64..128], rest: &[] };
    assert!(!is_what_was_checked(&f, &[twice, twice], &h), "shared bytes");
    let past = Part { offset: 4990, loaded: &[1; 100], rest: &[] };
    assert!(!is_what_was_checked(&f, &[past], &h), "past the file");
    let far = Part { offset: 9000, loaded: &[1; 100], rest: &[] };
    assert!(!is_what_was_checked(&f, &[far], &h), "beyond the file");
}
