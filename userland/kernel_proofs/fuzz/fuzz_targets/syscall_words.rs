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

//! Any numbers and bytes as the words three calls read, through the kernel's
//! own rules mounted by path: MkAppLaunch takes a word only from a window
//! that owns its listing, under that capsule's prefix, plain and short; an
//! MkData feed piece never wraps or runs past its feed; and an MkCapsuleLoad
//! artifact is copied whole, in pieces no longer than PIECE.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/syscall/microkernel/app_launch_word.rs"]
mod app_launch_word;
#[path = "../../../../src/syscall/microkernel/capsule_load/bounds.rs"]
mod bounds;
#[path = "../../../../src/syscall/microkernel/data/feed_piece.rs"]
mod feed_piece;

const LISTINGS: [(&str, &str); 3] = [("chat", "simplex"), ("chat", "other"), ("mail", "simplex")];
const WORDS: [(&str, &str); 2] = [("chat", "--user-display-name="), ("note", "--x=")];

fn launch(owns: u8, pick: u8, word: &[u8]) {
    let owns_c = |c: &str| match c {
        "chat" => owns & 1 != 0,
        "mail" => owns & 2 != 0,
        _ => owns & 4 != 0,
    };
    let listing = ["simplex", "other", "none"][pick as usize % 3];
    let Ok(Some(t)) = app_launch_word::admit_word(owns_c, listing, word, (&LISTINGS, &WORDS))
    else {
        return;
    };
    assert_eq!(t.as_bytes(), word);
    assert!(t.len() <= app_launch_word::MOST && !t.bytes().any(|b| b < 0x20 || b == 0x7f));
    let mine = LISTINGS.iter().any(|&(c, l)| c == "chat" && l == listing && owns_c(c));
    assert!(mine && t.starts_with(WORDS[0].1) && t.len() > WORDS[0].1.len());
}

fn feed(w: [u64; 4]) {
    let [buf, len, done, most] = w;
    match feed_piece::next_piece(buf, len, done, most) {
        Some((src, n)) => {
            assert_eq!(Some(src), buf.checked_add(done));
            assert_eq!(n, (len - done).min(most));
        }
        None => assert!(buf.checked_add(done).is_none() || done > len),
    }
}

fn artifact(kind: u8, len: u32) {
    use bounds::Artifact::*;
    let kind = [Elf, Cert, Manifest, Trailer, Args][kind as usize % 5];
    assert_eq!(bounds::admitted(kind, len), len != 0 && len as usize <= kind.max());
    let len = len as usize % (bounds::PIECE * 70);
    let mut at = 0;
    for (off, n) in bounds::pieces(len) {
        assert!(off == at && n > 0 && n <= bounds::PIECE);
        at += n;
    }
    assert_eq!(at, len);
}

fuzz_target!(|data: &[u8]| {
    let Some((h, b)) = data.split_first_chunk::<3>() else { return };
    match h[0] % 3 {
        0 => launch(h[1], h[2], b),
        1 => {
            let mut w = [0u64; 4];
            for (i, c) in b.chunks(8).take(4).enumerate() {
                w[i] = u64::from_le_bytes(core::array::from_fn(|j| *c.get(j).unwrap_or(&0)));
            }
            feed(w);
        }
        _ => artifact(h[1], u32::from_le_bytes(core::array::from_fn(|j| *b.get(j).unwrap_or(&0)))),
    }
});
