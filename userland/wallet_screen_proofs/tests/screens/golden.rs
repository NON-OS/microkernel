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

//! A frame against its golden in tests/goldens: within one pixel in twenty
//! thousand off by more than 8 in a channel. The wallet draws small text,
//! so a changed word moves a few hundred pixels of a 1080p frame; the
//! tolerance of setup_screen_proofs would let it through.

use crate::png::{decode, encode};
use crate::shot::Shot;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/goldens");

pub fn check(name: &str, shot: &Shot) {
    let path = format!("{DIR}/{name}_{}x{}.png", shot.w, shot.h);
    if std::env::var("WALLET_GOLDEN").is_ok_and(|v| v == "update") {
        std::fs::create_dir_all(DIR).expect("the goldens directory");
        std::fs::write(&path, encode(shot)).expect("written");
        return;
    }
    let bytes =
        std::fs::read(&path).unwrap_or_else(|_| panic!("no golden {path}: WALLET_GOLDEN=update"));
    let gold = decode(&bytes).expect("a golden this harness wrote");
    assert_eq!((gold.w, gold.h), (shot.w, shot.h), "{name}: size");
    let channel = |p: u32, q: u32, s: u32| ((p >> s) & 0xFF).abs_diff((q >> s) & 0xFF);
    let off = gold
        .px
        .iter()
        .zip(&shot.px)
        .filter(|(&p, &q)| [0, 8, 16].iter().any(|&s| channel(p, q, s) > 8))
        .count();
    assert!(off * 20_000 <= shot.px.len(), "{name}: {off} pixels off the golden");
}
