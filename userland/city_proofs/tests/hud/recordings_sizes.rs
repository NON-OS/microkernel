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

//! The list of recordings at every text size (hud/recordings.rs). It stands
//! inside the window's margins and over the keys at its foot, showing fewer recordings at a time where
//! the text is large; it follows the picked one, so each can be seen, and
//! where it shows only some, its keys say which. Every line fits inside it.
//! At the usual size it shows twelve at a time as it always has. Three
//! frames at Larger, Very large and Largest are held to one SHA-256 each.
//! The text size is per process, so the test runs itself again in a
//! process of its own.

use std::process::Command;

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Playhead;
use nonos_city::{render, Frame, Stats};
use nonos_hash::Sha256;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::ttf::text_scale::set_steps;

use super::city::hud::recordings;
use super::city::hud::style::{margin, pad, small};
use super::city::hud::{self, Hud};
use super::png;
use super::shots::slider;

fn check(w: u32, h: u32, steps: u8) {
    let say = format!("{w}x{h} size {steps}");
    let mut buf = vec![0u32; (w * h) as usize];
    let fb = PaintBuffer { pixels: &mut buf, stride_words: w, width: w, height: h };
    let inner = (recordings::width() - 2 * pad()) as i32;
    let fits = |text: &str| fb.measure_ttf(text, small()) <= inner;
    assert!(recordings::width() + 2 * margin() <= w, "{say}: wider than the window");
    assert!(fits(recordings::EMPTY), "{say}: {}", recordings::EMPTY);
    let rows = recordings::rows(w, h);
    assert!(rows >= 1, "{say}");
    for shown in 1..=rows {
        let tall = recordings::height(shown);
        let y = recordings::top(w, h, tall);
        let floor = recordings::floor(w, h);
        assert!(y >= margin() && y + tall <= floor, "{say}: {y}+{tall} over the keys at {floor}");
    }
    for names in [0, 1, 12, 13, 40] {
        for picked in 0..names.max(1) {
            let first = recordings::first(picked, rows);
            if names > 0 {
                assert!(first <= picked && picked < first + rows, "{say}: {picked} unseen");
            }
            let keys = recordings::keys(names, rows, first);
            assert!(fits(&keys), "{say}: {keys}");
            assert_eq!(names > rows, keys.contains(" of "), "{say}: {keys}");
        }
    }
}

fn frame(steps: u8) -> Vec<u32> {
    set_steps(steps);
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let names = (0..20).map(|i| format!("{:08x}aa.nevl", 0x3f2a_9100u32 + i)).collect();
    let hud = Hud { recordings: Some((names, 15)), look: "ASCII city", ..Hud::new() };
    let mut px = vec![0u32; 1280 * 720];
    render(&city, city.t_ms, &mut Frame::new(&mut px, 1280, 1280, 720).unwrap());
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: 1280, width: 1280, height: 720 };
    let live = slider(&city, Playhead::Live);
    hud::paint(&mut fb, &hud, &Stats::of(&city), &city, &live, None, 0);
    px
}

fn digest(px: &[u32]) -> String {
    let mut hash = Sha256::new();
    px.iter().for_each(|p| hash.update(&p.to_le_bytes()));
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Twenty recordings, the sixteenth picked, at Larger, Very large and Largest.
const GOLDEN: [&str; 3] = [
    "4ef788bafa46b7bb48eaba1699c15f9f6efca653d8c56acad256545d1978d112",
    "2898f5f174d7d9da88c8dfa5b34a91bc030522df2e27b4d70f3e2dfc286ce111",
    "db3ad813b85a4b5a0437f2c96a8c9183ca43e517c52a1877036319b08caf2bef",
];

const ALONE: &str = "CITY_RECORDINGS_SIZES_ALONE";

#[test]
fn the_list_of_recordings_stands_inside_the_window_and_shows_each() {
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().expect("the test binary's path");
        let name =
            "recordings_sizes::the_list_of_recordings_stands_inside_the_window_and_shows_each";
        let run = Command::new(me).args([name, "--exact"]).env(ALONE, "1").output();
        let run = run.expect("the test binary runs again");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    set_scale(4);
    for steps in 0..8u8 {
        set_steps(steps);
        for (w, h) in [(1024, 768), (1280, 720), (1920, 1080)] {
            check(w, h, steps);
        }
    }
    // At the usual size the list shows twelve at a time, as it always has.
    set_steps(1);
    assert_eq!(recordings::rows(1280, 720), 12);
    let tall = recordings::height(12);
    assert_eq!(recordings::top(1280, 720, tall), (720 - tall) / 2, "the list is not centred");
    let mut sums = Vec::new();
    for steps in [5, 6, 7] {
        let px = frame(steps);
        png::save(&format!("city_hud_recordings_size{steps}_1280x720"), &px, 1280);
        sums.push(digest(&px));
    }
    set_steps(1);
    assert_eq!(sums, GOLDEN.map(String::from).to_vec(), "the three frames");
}
