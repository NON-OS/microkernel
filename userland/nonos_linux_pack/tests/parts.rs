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
use nonos_linux_pack::{build, Kind, Pack, Piece, Refused, Source, MAX_PACK, PAGE};
use nonos_linux_pack::{ENTRY_LEN, HEADER_LEN, PIECE_LEN};

/// The data alignment and page digest width of format.rs, as the image
/// packer reads them (nonos_market_catalogue pack_size).
const DATA_ALIGN: usize = 4096;
const DIGEST_LEN: usize = 16;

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

/// The longest piece the image packer cuts (tools/nonos_linux_pack
/// image_pieces.py `room`): whole pages that, with the head of a pack of
/// it alone rounded up to the data, make at most one pack.
fn image_room(name_len: usize) -> usize {
    let mut n = MAX_PACK / PAGE * PAGE;
    loop {
        let head = HEADER_LEN + ENTRY_LEN + name_len + DIGEST_LEN * (n / PAGE) + PIECE_LEN;
        if head.div_ceil(DATA_ALIGN) * DATA_ALIGN + n <= MAX_PACK {
            return n;
        }
        n -= PAGE;
    }
}

/// `body` cut as the image packer cuts it, each piece a source.
fn image_pieces<'a>(name: &str, body: &'a [u8]) -> Vec<Source<'a>> {
    let room = image_room(name.len());
    let count = body.len().div_ceil(room) as u16;
    let whole = id(body);
    body.chunks(room)
        .enumerate()
        .map(|(n, chunk)| Source {
            piece: Some(Piece {
                number: n as u16,
                count,
                at: (n * room) as u64,
                whole: body.len() as u64,
                id: whole,
            }),
            ..src(name, Kind::File, false, chunk)
        })
        .collect()
}

#[test]
fn pieces_the_image_cut_are_each_a_part_and_give_the_file_back() {
    // The size of the LLVM library a package of llvm21-libs carries, past
    // one pack, as the image delivers it: already in pieces.
    let lib = noise(2 * MAX_PACK + 12_345, 11);
    let name = "usr/lib/libLLVM.so.21.1";
    let mut sources = image_pieces(name, &lib);
    assert_eq!(sources.len(), 3);
    sources.push(src("usr/lib/libLLVM.so.21", Kind::Link, false, b"libLLVM.so.21.1"));
    sources.push(src("usr/share/licenses/llvm21-libs/LICENSE", Kind::File, false, b"Apache-2.0\n"));
    let parts = split(sources, id).unwrap();
    assert_eq!(parts.len(), 4, "each piece a part of its own, the rest in one");
    let mut back = vec![0u8; lib.len()];
    let (mut pieces, mut rest) = (0, 0);
    for part in parts {
        let bytes = build(part).unwrap();
        assert!(bytes.len() <= MAX_PACK);
        let p = Pack::parse(&bytes).unwrap();
        if let Some(e) = p.find(name.as_bytes()) {
            let piece = e.piece.expect("a piece");
            assert_eq!((piece.whole as usize, piece.id), (lib.len(), id(&lib)));
            let mut at = piece.at as usize;
            for n in 0..e.pages.len() {
                let page = p.page(&e, n).unwrap();
                back[at..at + page.len()].copy_from_slice(page);
                at += page.len();
            }
            pieces += 1;
        }
        rest += usize::from(p.find(b"usr/lib/libLLVM.so.21").is_some());
    }
    assert_eq!((pieces, rest), (3, 1), "every piece once, the rest once");
    assert!(back == lib, "the whole put back is the library");
}

#[test]
fn pieces_small_enough_to_share_a_pack_still_go_in_parts_of_their_own() {
    // Two pieces of a file of three pages: one pack would name it twice.
    let body = noise(3 * PAGE, 17);
    let whole = id(&body);
    let piece = |n: u16, at: usize, len: usize| Source {
        piece: Some(Piece {
            number: n,
            count: 2,
            at: at as u64,
            whole: body.len() as u64,
            id: whole,
        }),
        ..src("f", Kind::File, false, &body[at..at + len])
    };
    let parts = split(vec![piece(0, 0, 2 * PAGE), piece(1, 2 * PAGE, PAGE)], id).unwrap();
    assert_eq!(parts.len(), 2);
    assert!(parts.into_iter().all(|p| build(p).is_ok()));
}

#[test]
fn a_piece_too_large_for_a_pack_of_its_own_is_refused() {
    let lib = noise(3 * MAX_PACK, 13);
    let mut sources = image_pieces("big", &lib);
    let at = sources[0].piece.unwrap();
    // Grown past what a pack of it alone holds, by a page.
    let room = image_room(3);
    let grown = &lib[..room + PAGE];
    sources[0] = Source { piece: Some(at), ..src("big", Kind::File, false, grown) };
    let parts = split(sources, id).unwrap();
    assert!(matches!(
        build(parts.into_iter().next().unwrap()),
        Err(Refused::Build | Refused::TooLarge)
    ));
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
