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

//! The web fonts of every tab together are held to one count for the
//! process: a face charges its bytes as it is installed and gives them
//! back as it goes, and none is installed past the count's ceiling. Its
//! own binary, so one thread holds every face it counts.

use capsule_browser_proofs::browser::fonts::font_resident::{held, PROCESS_FONT_BYTES};
use capsule_browser_proofs::browser::fonts::{clear, family_key, ingest_font, swap_faces, Faces};

fn font(file: &str) -> Vec<u8> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/fonts/");
    std::fs::read(format!("{dir}{file}")).expect("font fixture")
}

/* A face `bytes` long: a real one with room after its tables. */
fn padded(bytes: usize) -> Vec<u8> {
    let mut f = font("JetBrainsMono-Regular.ttf");
    f.resize(bytes, 0);
    f
}

#[test]
fn every_tab_s_faces_share_one_ceiling() {
    clear();
    assert_eq!(held(), 0);
    let mono = font("JetBrainsMono-Regular.ttf");
    assert!(ingest_font(family_key("pool mono"), mono.clone()));
    assert_eq!(held(), mono.len(), "a face charges its bytes");
    clear();
    assert_eq!(held(), 0, "and gives them back as it goes");

    /* One tab fills half the ceiling and goes out of view with its faces. */
    /* The largest face installed (registry MAX_FONT_BYTES). */
    let big = 2 * 1024 * 1024;
    let half = PROCESS_FONT_BYTES / 2 / big;
    for i in 0..half {
        assert!(ingest_font(family_key(&format!("a{i}")), padded(big)), "a{i}");
    }
    let mut out_of_view = Faces::default();
    swap_faces(&mut out_of_view);
    assert_eq!(held(), half * big, "a tab out of view keeps its count");

    /* The tab in view fills the rest, and the next face is refused. */
    let mut n = 0;
    while ingest_font(family_key(&format!("b{n}")), padded(big)) {
        n += 1;
        assert!(n <= 12, "a face fits past the ceiling");
    }
    assert_eq!(n, half, "the rest fits to the ceiling exactly");
    assert_eq!(held(), PROCESS_FONT_BYTES);

    /* The tab out of view letting go makes room again. */
    drop(out_of_view);
    assert!(ingest_font(family_key("after"), padded(big)));
    clear();
    assert_eq!(held(), 0);
}

#[test]
#[ignore = "a measure, run by hand: prints what faces hold"]
fn what_a_face_holds() {
    for f in ["GeistVariable.ttf", "GeistVariable.woff2", "JetBrainsMono-Regular.woff2"] {
        clear();
        assert!(ingest_font(family_key(f), font(f)), "{f}");
        println!("FACE {f}: file {} KiB, held {} KiB", font(f).len() / 1024, held() / 1024);
    }
    clear();
}
