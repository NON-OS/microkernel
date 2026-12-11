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
//! Slider pixels at the end of a saved recording at both display scales.

use std::process::Command;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::{Bounds, Playhead};
use nonos_city::{City, Stats};
use nonos_hash::Sha256;
use nonos_toolkit::design::scale::set_scale;

use super::city::hud::{self, Hud, Slider};

fn footer_digest(w: u32, h: u32, replaying: bool) -> [u8; 32] {
    let city = City::new();
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let bounds = Bounds { clock: 10_000, first: 0, end: 4_000 };
    let slider = Slider { playhead: Playhead::Live, bounds, label: "Recording" };
    let mut hud = Hud::new();
    hud.replaying = replaying.then(|| "city.nevl".into());
    hud::paint(&mut fb, &hud, &Stats::of(&city), &city, &slider, None, bounds.clock);

    let mut hash = Sha256::new();
    for pixel in &px[((h - hud::foot()) * w) as usize..] {
        hash.update(&pixel.to_le_bytes());
    }
    hash.finalize()
}

#[test]
fn the_end_of_a_recording_has_its_own_footer_at_both_scales() {
    // The global scale must stay isolated from the other HUD tests.
    const ALONE: &str = "CITY_RECORDING_END_ALONE";
    if std::env::var_os(ALONE).is_none() {
        let run = Command::new(std::env::current_exe().expect("test program"))
            .args([
                "recording_end::the_end_of_a_recording_has_its_own_footer_at_both_scales",
                "--exact",
            ])
            .env(ALONE, "1")
            .output()
            .expect("isolated HUD test");
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout));
        return;
    }
    let full_hd = [
        111, 81, 125, 53, 142, 67, 191, 9, 212, 149, 106, 13, 100, 137, 218, 48, 114, 241, 139, 15,
        247, 26, 100, 215, 119, 67, 92, 90, 70, 127, 105, 163,
    ];
    let ultra_hd = [
        34, 165, 45, 2, 113, 37, 92, 38, 124, 16, 109, 172, 8, 208, 196, 125, 87, 185, 242, 146,
        122, 182, 168, 171, 47, 196, 2, 3, 185, 197, 44, 165,
    ];
    for (w, h, scale, golden) in [(1920, 1080, 4, full_hd), (3840, 2160, 8, ultra_hd)] {
        set_scale(scale);
        let recording = footer_digest(w, h, true);
        assert_ne!(recording, footer_digest(w, h, false), "{w}x{h}: recording footer says live");
        assert_eq!(recording, golden, "{w}x{h} recording footer");
    }
}
