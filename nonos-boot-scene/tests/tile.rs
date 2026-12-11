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

//! The mark tile: it packs and unpacks to the same planes, stays inside
//! its size budget, and its directions survive two bytes.
#![cfg(feature = "bake")]

use nonos_boot_scene::math::v3;
use nonos_boot_scene::pack::{make, pack};
use nonos_boot_scene::tile::{oct, unoct, Tile};

#[test]
fn a_direction_survives_two_bytes() {
    for i in 0..400 {
        let a = i as f32 * 0.0157;
        let d =
            v3(a.cos() * (a * 0.7).sin(), (a * 1.3).cos(), a.sin() * (a * 0.7).sin() - 0.3).norm();
        let (x, y) = oct(d);
        assert!(unoct(x, y).dot(d) > 0.9985, "{d:?}");
    }
}

#[test]
fn the_tile_packs_back_to_itself_within_budget() {
    let size: u32 = std::env::var("TILE_SIZE").ok().and_then(|s| s.parse().ok()).unwrap_or(256);
    let t = make(size);
    let bytes = pack(&t);
    println!("tile {size}: {} KiB packed, {} KiB raw", bytes.len() / 1024, t.planes.len() / 1024);
    let back = Tile::decode(&bytes).expect("decodes");
    assert_eq!(back.size, size);
    assert!(back.planes == t.planes, "the planes come back the same");
    assert!(bytes.len() <= 250 * 1024, "{} bytes over the 250 KiB budget", bytes.len());
}
