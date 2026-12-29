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

//! A package too large for one pack, laid down as several (split.rs) and
//! named whole by one record (parts.rs), at the size of the real SimpleX
//! core: its program of 79,544,320 bytes cut into pieces of a fixed size,
//! each part one pack, and the whole put back together from them.

mod common;

use common::{src, vimish};
use nonos_linux_pack::parts::{decode, encode, whole, Part, PARTS_MAGIC};
use nonos_linux_pack::split::{piece_room, split, MAX_PARTS};
use nonos_linux_pack::{build, Kind, Pack, Refused, Source, MAX_PACK, PAGE};

/// The size of simplex-chat v7.0.3, the core the window runs.
const CORE: usize = 79_544_320;

fn id(b: &[u8]) -> [u8; 16] {
    let mut out = [0u8; 16];
    out.copy_from_slice(&blake3::hash(b).as_bytes()[..16]);
    out
}

/// Bytes no two pages of which are alike.
fn noise(len: usize, seed: u32) -> Vec<u8> {
    let mut x = seed | 1;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as u8
        })
        .collect()
}

#[test]
fn a_package_that_fits_one_pack_is_the_one_pack_it_was() {
    let parts = split(vimish(), id).unwrap();
    assert_eq!(parts.len(), 1);
    let one = parts.into_iter().next().unwrap();
    assert_eq!(build(one).unwrap(), build(vimish()).unwrap());
}

#[test]
fn the_core_is_laid_down_in_parts_that_each_build_and_give_it_back() {
    let core = noise(CORE, 7);
    let trailer = noise(900, 3);
    let sources = vec![
        src("usr/bin/simplex-chat", Kind::File, true, &core),
        src("usr/bin/simplex-chat.zk_trailer.bin", Kind::File, false, &trailer),
        src("usr/share/doc/simplex-chat/copyright", Kind::File, false, b"AGPL-3.0\n"),
    ];
    let parts = split(sources, id).unwrap();
    assert_eq!(parts.len(), 3, "two pieces of the program and one of the rest");
    let mut back = Vec::new();
    let mut seen_small = 0;
    for part in parts {
        let bytes = build(part).unwrap();
        assert!(bytes.len() <= MAX_PACK);
        let p = Pack::parse(&bytes).unwrap();
        if let Some(e) = p.find(b"usr/bin/simplex-chat") {
            let piece = e.piece.expect("a piece");
            assert_eq!(
                (piece.at as usize, piece.whole as usize, piece.id),
                (back.len(), CORE, id(&core))
            );
            for n in 0..e.pages.len() {
                back.extend_from_slice(p.page(&e, n).unwrap());
            }
        }
        seen_small += usize::from(p.find(b"usr/share/doc/simplex-chat/copyright").is_some());
    }
    assert_eq!(seen_small, 1, "the small files once");
    assert!(back == core, "the whole put back is the core");
}

#[test]
fn a_piece_is_the_most_a_pack_holds_and_no_more() {
    for name in [1usize, 20, 255] {
        let room = piece_room(name);
        assert_eq!(room % PAGE, 0);
        assert!(room > MAX_PACK - MAX_PACK / 64, "{name}: a piece is nearly a whole pack");
        let n = "a".repeat(name);
        let fits = |len: usize| {
            let whole = noise(len + 4 * PAGE, 9);
            let mut s = split(vec![src(&n, Kind::File, false, &whole)], id).unwrap();
            build(s.remove(0)).map(|b| b.len())
        };
        assert!(fits(room).unwrap() <= MAX_PACK, "{name}: the first piece builds");
    }
}

#[test]
fn small_files_past_one_pack_go_on_in_the_next() {
    let mb: Vec<Vec<u8>> = (0..70).map(|i| noise(1 << 20, i + 1)).collect();
    let names: Vec<String> = (0..70).map(|i| format!("usr/share/x/{i:03}")).collect();
    let sources: Vec<Source> =
        names.iter().zip(&mb).map(|(n, b)| src(n, Kind::File, false, b)).collect();
    let parts = split(sources, id).unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts.iter().map(Vec::len).sum::<usize>(), 70, "every file once");
    assert!(parts.iter().flatten().all(|s| s.piece.is_none()), "no file is cut that fits");
    let mut last: Option<Vec<u8>> = None;
    for part in parts {
        assert!(last.as_ref().is_none_or(|l| l < &part[0].name), "in name order");
        last = part.last().map(|s| s.name.clone());
        assert!(build(part).unwrap().len() <= MAX_PACK);
    }
}

#[test]
fn a_source_already_a_piece_is_not_split() {
    let core = noise(CORE, 5);
    let mut pieced = split(vec![src("big", Kind::File, false, &core)], id).unwrap();
    let piece = pieced.remove(0).remove(0);
    assert!(piece.piece.is_some());
    let small = noise(10, 1);
    let again = vec![piece, src("small", Kind::File, false, &small)];
    assert!(matches!(split(again, id), Err(Refused::Build)));
}

fn part(n: u8) -> Part {
    Part { digest: [n; 32], len: u64::from(n) * 4096 }
}

#[test]
fn the_record_reads_back_as_written_and_nothing_else() {
    let parts = [part(1), part(2), part(3)];
    let r = encode(b"simplex-chat", &parts).unwrap();
    assert_eq!(&r[..8], &PARTS_MAGIC);
    assert_eq!(decode(&r), Some((&b"simplex-chat"[..], parts.to_vec())));
    assert_eq!(encode(b"one", &parts[..1]), None, "one part needs no record");
    assert_eq!(encode(b"a~b", &parts), None, "a part name is cut at ~");
    assert_eq!(encode(b"a/b", &parts), None);
    assert_eq!(encode(b"", &parts), None);
    assert!(encode(b"x", &vec![part(1); MAX_PARTS + 1]).is_none());
    assert_eq!(decode(&r[..r.len() - 1]), None, "cut short");
    assert_eq!(decode(&[r.clone(), vec![0]].concat()), None, "a byte too many");
    let mut pad = r.clone();
    pad[13] = 1;
    assert_eq!(decode(&pad), None);
    let mut magic = r.clone();
    magic[0] = b'X';
    assert_eq!(decode(&magic), None);
    let empty = encode(b"x", &[Part { len: 0, ..part(1) }, part(2)]).unwrap();
    assert_eq!(decode(&empty), None, "an empty part");
    let huge = encode(b"x", &[Part { len: MAX_PACK as u64 + 1, ..part(1) }, part(2)]).unwrap();
    assert_eq!(decode(&huge), None, "a part past one pack");
}

#[test]
fn a_part_missing_swapped_out_of_place_or_twice_refuses_the_whole() {
    let parts = [part(1), part(2), part(3)];
    let r = encode(b"core", &parts).unwrap();
    let found = |order: &[(usize, Part)]| whole(&r, b"core", order);
    assert!(found(&[(1, part(1)), (2, part(2)), (3, part(3))]));
    assert!(found(&[(3, part(3)), (1, part(1)), (2, part(2))]), "found in any order");
    assert!(!found(&[(1, part(1)), (2, part(2))]), "missing");
    assert!(!found(&[(1, part(1)), (2, part(3)), (3, part(2))]), "swapped");
    assert!(!found(&[(1, part(1)), (2, part(2)), (3, part(9))]), "another part");
    assert!(!found(&[(1, part(1)), (1, part(1)), (3, part(3))]), "twice");
    assert!(!found(&[(1, part(1)), (2, part(2)), (3, part(3)), (4, part(4))]), "one more");
    assert!(!found(&[(0, part(1)), (2, part(2)), (3, part(3))]), "no part 0");
    assert!(!found(&[(1, part(1)), (2, part(2)), (4, part(3))]), "past the count");
    assert!(!whole(&r, b"other", &[(1, part(1)), (2, part(2)), (3, part(3))]), "another package");
    assert!(!whole(b"not a record", b"core", &[(1, part(1))]));
}
