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

//! A piece of a larger file as the tar of an image member carries it
//! (tar_piece.rs): the pax record read whole or not at all, given to the
//! file after it and to nothing else, and the name a package record
//! holds each piece by (member/piece.rs).

use nonos_linux_pack::Piece;

use crate::install::member::piece::{recorded, undeclared};
use crate::install::tar::{walk, Kind};
use crate::install::tar_piece::piece;

use super::tar_build::{block, file, head};

const ID: &str = "00112233445566778899aabbccddeeff";

fn id() -> [u8; 16] {
    core::array::from_fn(|i| (i as u8) * 0x11)
}

fn pax(kv: &str) -> Vec<u8> {
    let body = kv.len() + 2;
    let len = (1..).map(|d| body + d).find(|n| n.to_string().len() + body == *n).unwrap();
    let rec = format!("{len} {kv}\n");
    [head("PaxHeaders/x", &format!("{:o}", rec.len()), b'x', "", None), block(rec.as_bytes())]
        .concat()
}

#[test]
fn a_piece_record_reads_whole() {
    let want = Piece { number: 1, count: 3, at: 67108864, whole: 150077440, id: id() };
    assert_eq!(piece(format!("1 3 67108864 150077440 {ID}").as_bytes()), Some(want));
}

#[test]
fn a_piece_record_that_does_not_read_whole_is_none() {
    for bad in [
        "1 3 4096 8192".to_string(),
        format!("1 3 4096 8192 {ID} 7"),
        format!("1  3 4096 8192 {ID}"),
        format!("01 3 4096 8192 {ID}"),
        format!("1 70000 4096 8192 {ID}"),
        format!("1 3 -4096 8192 {ID}"),
        format!("1 3 4096 18446744073709551616 {ID}"),
        format!("1 3 4096 8192 {}", ID.to_uppercase()),
        format!("1 3 4096 8192 {}", &ID[..30]),
    ] {
        assert_eq!(piece(bad.as_bytes()), None, "{bad}");
    }
}

#[test]
fn the_record_goes_to_the_file_after_it_alone() {
    let rec = format!("NONOS.piece=0 2 0 8192 {ID}");
    let data = [
        pax(&rec),
        file("usr/lib/big", b"first"),
        file("usr/lib/after", b"plain"),
        pax(&rec),
        head("usr/lib/dir", "0", b'5', "", None),
        file("usr/lib/last", b"plain"),
    ]
    .concat();
    let w = walk(&data);
    let got: Vec<(&[u8], bool)> =
        w.entries.iter().map(|e| (e.name.as_slice(), e.piece.is_some())).collect();
    assert_eq!(
        got,
        [
            (&b"usr/lib/big"[..], true),
            (b"usr/lib/after", false),
            (b"usr/lib/dir", false),
            (b"usr/lib/last", false)
        ]
    );
    assert!(matches!(w.entries[2].kind, Kind::Dir));
    assert_eq!(w.entries[0].piece.unwrap().whole, 8192);
}

#[test]
fn the_first_piece_holds_the_path_and_each_later_one_a_name_no_member_has() {
    let p = |number| Some(Piece { number, count: 3, at: 0, whole: 1, id: id() });
    assert_eq!(recorded(b"/usr/lib/libLLVM.so", None), b"/usr/lib/libLLVM.so");
    assert_eq!(recorded(b"/usr/lib/libLLVM.so", p(0)), b"/usr/lib/libLLVM.so");
    assert_eq!(recorded(b"/usr/lib/libLLVM.so", p(2)), b"/usr/lib/libLLVM.so/../2");
    let refused = crate::install::member::name::member_refused(b"usr/lib/libLLVM.so/../2");
    assert!(refused.is_some(), "no member names a later piece's record");
}

#[test]
fn a_piece_is_placed_only_where_the_image_declares_pieces() {
    let p = Some(Piece { number: 0, count: 2, at: 0, whole: 8192, id: id() });
    assert!(undeclared(p, false), "an apk, or a version 1 image's member");
    assert!(!undeclared(p, true));
    assert!(!undeclared(None, false));
}
