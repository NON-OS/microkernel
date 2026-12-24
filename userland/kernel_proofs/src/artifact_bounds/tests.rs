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

use super::bounds::{
    admitted, pieces, Artifact, ARGS_MAX, ELF_MAX, PIECE, RECORD_MAX, TRAILER_MAX,
};

const ALL: [Artifact; 5] =
    [Artifact::Elf, Artifact::Cert, Artifact::Manifest, Artifact::Trailer, Artifact::Args];

#[test]
fn the_audits_call_no_longer_copies_eighty_mebibytes() {
    // Five 16 MiB buffers were all accepted; now only the image may be one.
    let big = 16 * 1024 * 1024u32;
    assert!(admitted(Artifact::Elf, big));
    for kind in [Artifact::Cert, Artifact::Manifest, Artifact::Trailer, Artifact::Args] {
        assert!(!admitted(kind, big), "{kind:?} took 16 MiB");
    }
    let most: usize = ALL.iter().map(|k| k.max()).sum();
    assert!(most < 17 * 1024 * 1024, "{most} bytes at most per call");
}

#[test]
fn each_bound_is_its_own_edge() {
    for kind in ALL {
        let max = kind.max() as u32;
        assert!(!admitted(kind, 0), "{kind:?} took an empty blob");
        assert!(admitted(kind, 1));
        assert!(admitted(kind, max));
        assert!(!admitted(kind, max + 1), "{kind:?} took one past its bound");
        assert!(!admitted(kind, u32::MAX));
    }
}

#[test]
fn every_shipped_artifact_fits_with_room() {
    // The tree's own trust set: each of its records and trailers must pass,
    // with the bound at least twice the largest, so a capsule that grows
    // does not meet it first.
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-data/trust/capsules");
    let mut seen = [0usize; 3];
    for entry in std::fs::read_dir(dir).expect("trust set") {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        let (slot, kind) = if name.ends_with(".nonos_id_cert.bin") {
            (0, Artifact::Cert)
        } else if name.ends_with(".manifest.bin") {
            (1, Artifact::Manifest)
        } else if name.ends_with(".zk_trailer.bin") {
            (2, Artifact::Trailer)
        } else {
            continue;
        };
        let len = entry.metadata().unwrap().len() as usize;
        assert!(admitted(kind, len as u32), "{name}: {len} bytes refused");
        seen[slot] = seen[slot].max(len);
    }
    assert!(seen.iter().all(|&n| n > 0), "no artifacts found: {seen:?}");
    assert!(2 * seen[0] <= RECORD_MAX && 2 * seen[1] <= RECORD_MAX, "{seen:?}");
    assert!(2 * seen[2] <= TRAILER_MAX, "{seen:?}");
}

#[test]
fn the_largest_trailer_the_parser_takes_fits() {
    // parse_v4: 13 header bytes, a v3 path of 9 + 32 * depth + depth / 8
    // bytes at depth 32, a 4-byte proof length and a proof of 256 KiB.
    let depth: usize = 32;
    let largest = 13 + (9 + 32 * depth + depth.div_ceil(8)) + 4 + 256 * 1024;
    assert!(admitted(Artifact::Trailer, largest as u32), "{largest}");
}

#[test]
fn args_match_argv() {
    // MkProcSpawn refused args past ARGV_BYTES_MAX before; MkCapsuleLoad now
    // does the same, where it once copied 16 MiB to drop them at spawn. 32 KiB
    // holds a start header full to its bounds with room for the arguments.
    assert_eq!(ARGS_MAX, 32768);
    assert_eq!(ELF_MAX, 16 * 1024 * 1024);
}

#[test]
fn pieces_cover_the_blob_once_in_order() {
    for len in [1, PIECE - 1, PIECE, PIECE + 1, 3 * PIECE, ELF_MAX - 7, ELF_MAX] {
        let mut next = 0;
        for (at, n) in pieces(len) {
            assert_eq!(at, next, "len {len}");
            assert!(n > 0 && n <= PIECE, "len {len}: piece of {n}");
            next = at + n;
        }
        assert_eq!(next, len);
    }
    assert_eq!(pieces(0).count(), 0);
    // A whole image yields its CPU 63 times, never holding it for more than
    // one piece.
    assert_eq!(pieces(ELF_MAX).count(), 64);
}
