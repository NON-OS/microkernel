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

//! The display at the three largest text sizes in the window the City opens
//! at, 1280x720, and at 1920x1080 (hud/room.rs): where the panels do not all
//! fit where they stand, the lower ones give way to further pages. On every
//! page no two panels meet and each stands over the time slider; every panel
//! is on a page, whole or in all of its rows; each page says at its foot
//! what the next holds; the keys at the foot wrap, never a key cut. At the
//! usual size the panels stand where they always have. Three frames are held
//! to one SHA-256 each. The text size is per process, so the test runs itself
//! again in a process of its own.

use std::process::Command;

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::{PaintBuffer, KEY_PAGE_DOWN, KEY_PAGE_UP};
use nonos_city::{City, Stats};
use nonos_hash::Sha256;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::paint::measure_ttf;
use nonos_toolkit::ttf::text_scale::set_steps;

use super::city::hud::room::{self, Part};
use super::city::hud::style::small;
use super::city::hud::{self, Hud};
use super::city::mode::{on_key, Action, Mode};
use super::shots::slider;

/// Larger, Very large and Largest.
const LARGE: [u8; 3] = [5, 6, 7];

/// Every mode the planner lays, with and without the legend, live and replaying.
fn huds() -> Vec<Hud> {
    let mut out = Vec::new();
    for mode in [Mode::Watch, Mode::Command, Mode::Spectate, Mode::Street] {
        for legend in [false, true] {
            for replaying in [None, Some(String::from("0123456789abcdef.nevl"))] {
                out.push(Hud { mode, legend, picked: 3, replaying, ..Hud::new() });
            }
        }
    }
    out
}

fn meets(a: (u32, u32, u32, u32), b: (u32, u32, u32, u32)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// Each row of a list and each other panel, as often as the pages show it.
fn shown(pages: &[room::Page]) -> Vec<(&'static str, usize)> {
    let mut out = Vec::new();
    for page in pages {
        for &(part, _) in page {
            match part {
                Part::Numbers(a, b) => out.extend((a..b).map(|i| ("numbers", i))),
                Part::Legend(a, b) => out.extend((a..b).map(|i| ("legend", i))),
                other => out.push((other.name(), 0)),
            }
        }
    }
    out.sort();
    out
}

fn wanted(city: &City, hud: &Hud) -> Vec<(&'static str, usize)> {
    shown(&[room::parts(city, hud).into_iter().map(|p| (p, (0, 0, 0, 0))).collect()])
}

fn check(city: &City, hud: &Hud, (w, h): (u32, u32), steps: u8) {
    let mut px = vec![0u32; (w * h) as usize];
    let fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let say = format!("{w}x{h} size {steps} {:?} legend {}", hud.mode, hud.legend);
    if room::fits_usual(&fb, city, hud) {
        // In the window the City opens at, the largest size never fits.
        assert!((w, steps) != (1280, 7), "{say}: fits as it stands");
        return;
    }
    let pages = room::pages(&fb, city, hud);
    let floor = room::floor(w, h);
    for (i, page) in pages.iter().enumerate() {
        for (j, &(a, r)) in page.iter().enumerate() {
            assert!(r.0 + r.2 <= w && r.1 + r.3 <= floor, "{say}: {a:?} at {r:?} past the room");
            for &(b, s) in &page[j + 1..] {
                assert!(!meets(r, s), "{say} page {i}: {a:?} {r:?} meets {b:?} {s:?}");
            }
        }
        if pages.len() > 1 {
            let note = room::note(&fb, &pages, i);
            let next = &pages[(i + 1) % pages.len()];
            assert!(note.contains("Page Down"), "{say}: {note}");
            assert!(measure_ttf(&note, small()) as u32 + 64 <= w, "{say}: {note} cut");
            assert!(
                next.iter().all(|(p, _)| note.contains(p.name())) || note.ends_with("the next")
            );
        }
    }
    assert_eq!(shown(&pages), wanted(city, hud), "{say}: a panel on no page, or on two");
}

/// Command with the legend, on page `page`.
fn command(page: i32) -> Hud {
    Hud { mode: Mode::Command, legend: true, picked: 3, page, ..Hud::new() }
}

/// The display drawn on black.
fn frame(city: &City, hud: &Hud, (w, h): (u32, u32)) -> Vec<u32> {
    let mut px = vec![0xFF00_0000u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let live = slider(city, nonos_city::recorder::Playhead::Live);
    hud::paint(&mut fb, hud, &Stats::of(city), city, &live, None, 0);
    px
}

fn digest(px: &[u32]) -> String {
    let mut hash = Sha256::new();
    px.iter().for_each(|p| hash.update(&p.to_le_bytes()));
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Command with the legend at 1280x720, page one, at Larger, Very large and Largest.
const GOLDEN: [&str; 3] = [
    "41c65f63f7b4912b7f1e049f1f1ffa053856302ef088e0d9a76683925ffeda41",
    "d699dea2bfc41acad0c3c0fbc52be50e3eaa0dc740a4fc7b8b2c553f8d271a0a",
    "ce0af699c69f5b3e55f4c779e1b5b7325cedb5a29c222a307730d6c6ec9d526e",
];

const ALONE: &str = "CITY_HUD_GIVE_WAY_ALONE";

#[test]
fn at_a_large_text_size_the_lower_panels_give_way_to_pages() {
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().expect("the test binary's path");
        let name = "give_way::at_a_large_text_size_the_lower_panels_give_way_to_pages";
        let run = Command::new(me).args([name, "--exact"]).env(ALONE, "1").output();
        let run = run.expect("the test binary runs again");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    set_scale(4);
    let city = replay(TERMINAL16).expect("the recorded log reads");
    // At the usual size every panel stands where it always has.
    set_steps(1);
    for hud in huds() {
        for (w, h) in [(1280u32, 720u32), (1920, 1080)] {
            let mut px = vec![0u32; (w * h) as usize];
            let fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
            assert!(room::fits_usual(&fb, &city, &hud), "{w}x{h} {:?} gave way", hud.mode);
        }
    }
    let mut sums = Vec::new();
    for steps in LARGE {
        set_steps(steps);
        for hud in huds() {
            check(&city, &hud, (1280, 720), steps);
            check(&city, &hud, (1024, 768), steps);
            check(&city, &hud, (1920, 1080), steps);
        }
        // Each key whole on its line, every key once.
        let lines = super::city::hud::keys::lines(1280, "Neon megacity");
        for line in &lines {
            assert!(measure_ttf(line, small()) as u32 + 32 <= 1280, "{line} cut");
        }
        // The street map and the slider stand on the keys' top line.
        assert_eq!(
            hud::foot_at(1280) > hud::foot(),
            lines.len() > 1,
            "size {steps}: the foot of {} lines of keys",
            lines.len()
        );
        let joined = lines.join("   ");
        assert!(joined.starts_with("W Work") && joined.ends_with("D Look: Neon megacity"));
        let px = frame(&city, &command(0), (1280, 720));
        super::png::save(&format!("city_give_way_command_legend_size{steps}_1280x720"), &px, 1280);
        sums.push(digest(&px));
        // Page Down turns to another page, and round the pages back to the
        // first; Page Up from the first turns to the last.
        let mut px2 = vec![0u32; 1280 * 720];
        let fb = PaintBuffer { pixels: &mut px2, stride_words: 1280, width: 1280, height: 720 };
        let n = room::pages(&fb, &city, &command(0)).len() as i32;
        assert!(n > 1, "size {steps}: one page");
        assert_ne!(
            px,
            frame(&city, &command(1), (1280, 720)),
            "size {steps}: page two is page one"
        );
        assert_eq!(px, frame(&city, &command(n), (1280, 720)), "size {steps}: round the pages");
        assert_eq!(
            frame(&city, &command(-1), (1280, 720)),
            frame(&city, &command(n - 1), (1280, 720))
        );
    }
    set_steps(1);
    assert_eq!(on_key(Mode::Watch, KEY_PAGE_DOWN), Action::Page(1));
    assert_eq!(on_key(Mode::Street, KEY_PAGE_UP), Action::Page(-1));
    assert_eq!(sums, GOLDEN.map(String::from).to_vec(), "the three frames");
}
