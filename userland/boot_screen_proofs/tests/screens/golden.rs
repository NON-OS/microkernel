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

//! The stills the films hold, checked in as PNG under tests/goldens and
//! compared pixel by pixel. A pixel may differ by up to 8 in a channel; up to
//! 1 in 2000 pixels may differ by more. BOOT_GOLDEN=update writes the frames
//! as the new goldens. Every state at three sizes is held as a hash in
//! nonos-bootloader/boot_proofs.

use boot_screen_proofs::screen::{shoot, Shot};

use crate::png::{decode, encode};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/goldens");

pub fn check(name: &str, shot: &Shot) {
    let path = format!("{DIR}/{name}_{}x{}.png", shot.w, shot.h);
    if std::env::var("BOOT_GOLDEN").is_ok_and(|v| v == "update") {
        std::fs::create_dir_all(DIR).expect("the goldens directory");
        std::fs::write(&path, encode(shot)).expect("written");
        return;
    }
    let bytes =
        std::fs::read(&path).unwrap_or_else(|_| panic!("no golden {path}: BOOT_GOLDEN=update"));
    let gold = decode(&bytes).expect("a golden this harness wrote");
    assert_eq!((gold.w, gold.h), (shot.w, shot.h), "{name}: size");
    let channel = |p: u32, q: u32, s: u32| ((p >> s) & 0xFF).abs_diff((q >> s) & 0xFF);
    let off = gold
        .px
        .iter()
        .zip(&shot.px)
        .filter(|(&p, &q)| [0, 8, 16].iter().any(|&s| channel(p, q, s) > 8))
        .count();
    assert!(
        off * 2000 <= shot.px.len(),
        "{name} at {}x{}: {off} pixels off the golden",
        shot.w,
        shot.h
    );
}

#[test]
fn a_golden_reads_back_as_written() {
    let shot = shoot(64, 48, 3, || {
        for y in 7..16 {
            boot_screen_proofs::display::gop::put_row(5, y, &[0xFF66_FFFF; 20]);
        }
    });
    let back = decode(&encode(&shot)).expect("decodes");
    assert_eq!((back.w, back.h), (shot.w, shot.h));
    assert!(back.px.iter().zip(&shot.px).all(|(p, q)| (p ^ q) & 0x00FF_FFFF == 0));
}
