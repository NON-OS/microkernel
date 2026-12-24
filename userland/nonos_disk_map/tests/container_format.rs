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

//! The container's own numbers. The digests were computed outside this
//! crate, by a separate FNV-1a implementation over the same offset basis and
//! prime; the empty input gives the offset basis back, as FNV-1a must.

use nonos_disk_map::*;

fn hex(d: [u8; 16]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn digest16_is_fnv1a_128() {
    assert_eq!(hex(digest16(b"")), "6c62272e07bb014262b821756295c58d");
    assert_eq!(hex(digest16(b"a")), "d228cb696f1a8caf78912b704e4a8964");
    assert_eq!(hex(digest16(b"NONOSTR1")), "f8be8e70b3659a76cd841662f8ac9daf");
}

#[test]
fn a_full_store_fits_below_the_plan() {
    let table = HEADER_LEN + ENTRY_LEN * MAX_ENTRIES;
    assert_eq!(TOC_SPAN % SECTOR_SIZE, 0);
    assert!(TOC_SPAN >= table && TOC_SPAN - SECTOR_SIZE < table);
    /*
     * Every payload rounded up to a sector, at most one sector more each.
     */
    let padded = MAX_TOTAL_BYTES + STREAMED_MAX_BYTES + (MAX_ENTRIES * SECTOR_SIZE) as u64;
    let end = STORE_BASE_LBA * SECTOR_SIZE as u64 + TOC_SPAN as u64 + padded;
    assert!(end <= STORE_END_LBA * SECTOR_SIZE as u64);
}

/// The store of the shared test image as the build machine measured it
/// (tools/nonos_test_image/store-sizes.txt): (bytes, path) of each entry of
/// 1 MB or more, and the bytes of all the smaller ones.
fn test_image_store() -> (Vec<(u64, String)>, u64) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/nonos_test_image/store-sizes.txt");
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let (mut rows, mut rest) = (Vec::new(), None);
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (size, path) = line.split_once(' ').expect("BYTES PATH");
        let size: u64 = size.parse().expect("bytes");
        if path == "rest" {
            rest = Some(size);
        } else {
            rows.push((size, path.to_owned()));
        }
    }
    (rows, rest.expect("a rest line"))
}

/*
 * The store of the test image fits its loaded bound and the window below
 * the plan with the measured sizes, a full table and the streamed bound,
 * because its packs ride in NONOS-TOOLS: loaded, the same entries would
 * pass the bound.
 */
#[test]
fn the_test_image_store_fits_with_its_packs_in_the_tools_region() {
    let (rows, rest) = test_image_store();
    let packs: Vec<(u64, &str)> = rows
        .iter()
        .filter(|(_, p)| p.starts_with("/toolchains/"))
        .map(|(s, p)| (*s, p.as_str()))
        .collect();
    assert_eq!(
        packs,
        [
            (28_315_687, "/toolchains/r-test/r-test.pack"),
            (18_376_218, "/toolchains/java-test/java-test.pack")
        ]
    );
    let loaded: u64 = rows
        .iter()
        .filter(|(_, p)| !p.starts_with("/toolchains/") && !streamed(p))
        .map(|(s, _)| s)
        .sum::<u64>()
        + rest;
    assert!(loaded <= MAX_TOTAL_BYTES, "{loaded} loaded past {MAX_TOTAL_BYTES}");
    let padded = loaded + STREAMED_MAX_BYTES + (MAX_ENTRIES * SECTOR_SIZE) as u64;
    let end = STORE_BASE_LBA * SECTOR_SIZE as u64 + TOC_SPAN as u64 + padded;
    assert!(end <= STORE_END_LBA * SECTOR_SIZE as u64, "{end} past the plan");
    let with_packs = loaded + packs.iter().map(|(s, _)| s).sum::<u64>();
    assert!(with_packs > MAX_TOTAL_BYTES, "loaded, the packs would fit after all");
}

#[test]
fn names_are_ascii_without_nul_and_fit_the_field() {
    assert!(valid_name("/nonos/setup/answers"));
    assert!(valid_name(&format!("/{}", "a".repeat(NAME_LEN - 1))));
    assert!(!valid_name(&format!("/{}", "a".repeat(NAME_LEN))));
    assert!(!valid_name(&"a".repeat(NAME_LEN + 1)));
    assert!(!valid_name(""));
    assert!(!valid_name("/a\0b"));
    assert!(!valid_name("/caf\u{e9}"));
}

/*
 * A name is a path vfs's `normalize` leaves as it is, so a lookup can reach
 * it; nothing that climbs, doubles a slash, or spells a component as a dot.
 */
#[test]
fn names_are_normalized_absolute_paths() {
    for ok in ["/a", "/capsules/x.elf", "/home/My Files/a b.txt", "/a/b/c", "/.hidden", "/a..b"] {
        assert!(valid_name(ok), "{ok}");
    }
    let refused = [
        "a",
        "relative/path",
        "/",
        "//a",
        "/a//b",
        "/a/",
        "/.",
        "/..",
        "/a/./b",
        "/capsules/../nonos/setup/answers",
        "/a/..",
        "/a\nb",
        "/a\tb",
        "/a\x7fb",
        "/a\x1bb",
    ];
    for bad in refused {
        assert!(!valid_name(bad), "{bad:?}");
    }
}
