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

//! The neon and ASCII looks of the fixture, pinned by the SHA-256 of three
//! frames each, presented onto a 1920x1080 screen. A change that only makes
//! drawing faster leaves both digests as they are; one that changes a pixel
//! of either look has to say so here.

use city_neon::iso::TILE;
use city_neon::Neon;
use nonos_hash::Sha256;

use super::neon::neon_city;

const SCREEN: (usize, usize) = (1920, 1080);
/// The picture is drawn at half the screen each way and scaled up twice.
const K: usize = 2;

/// The digest of a look: 0 the ASCII one, drawn close up, 1 the neon one a
/// half back, as the City draws each (examples/neon_bench.rs).
fn digest(look: u32) -> String {
    let city = neon_city();
    let (sw, sh) = SCREEN;
    let (w, h) = (sw / K, sh / K);
    let (mut n, mut screen, mut hash) = (Neon::new(), vec![0u32; sw * sh], Sha256::new());
    for i in 0..3u64 {
        let now = city.t_ms + 60_000 + i * 16;
        n.render(&city, now, (TILE * 4, TILE * 4), look, w, h);
        if look == 0 {
            n.present_ascii(&mut screen, sw, (sw, sh), (0, 0), K);
        } else {
            n.present(&mut screen, sw, (sw, sh), (0, 0), K);
        }
        screen.iter().for_each(|p| hash.update(&p.to_le_bytes()));
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn the_neon_and_ascii_looks_draw_their_pinned_frames() {
    assert_eq!(
        digest(0),
        "18444f158f1136d92a254f5cfdd5167ddbd9b21d7eee65d494660aa2d33e5f3a",
        "the ASCII look"
    );
    assert_eq!(
        digest(1),
        "abe9f86424b570e30f3aab505edfa9fd70b3783583caaa7e3a4b445b1fb7e01a",
        "the neon look"
    );
}
