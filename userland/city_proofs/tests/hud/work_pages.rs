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

//! The Work view at the three largest text sizes in the window the City
//! opens at (hud/work/frame.rs): where its parts do not fit where they
//! stand, they are laid one under another as wide as the window and give
//! way to further pages. Over the real run of the forge, at each moment and
//! size, no two parts of a page meet and each stands over the pill at the
//! page's foot; every line of the goal, every agent and every other part is
//! on a page, once; each page names what the next holds; the steps wrap so
//! every name and state is whole. At the usual size every part stands where
//! it always has. Three frames are held to one SHA-256 each. The text size
//! is per process, so the test runs itself again in a process of its own.

use std::process::Command;

use city_proofs::replay_to;
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Playhead;
use nonos_city::{City, Stats};
use nonos_hash::Sha256;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::ttf::text_scale::set_steps;

use super::city::hud::style::{margin, px, small};
use super::city::hud::work::frame::{self, Part};
use super::city::hud::work::pipeline;
use super::city::hud::{self, Hud};
use super::city::mode::Mode;
use super::shots::slider;
use super::work::PALINDROME;

const LARGE: [u8; 3] = [5, 6, 7];

fn fb(px: &mut [u32], w: u32, h: u32) -> PaintBuffer<'_> {
    PaintBuffer { pixels: px, stride_words: w, width: w, height: h }
}

/// Each line of the goal, each agent, and each other part, as often as the
/// pages show it.
fn shown(pages: &[frame::Page]) -> Vec<(&'static str, usize)> {
    let mut out = Vec::new();
    for page in pages {
        for &(part, ..) in page {
            match part {
                Part::Head(a, b) => out.extend((a..b).map(|i| ("goal", i))),
                Part::Agents(a, b) => out.extend((a..b).map(|i| ("agent", usize::from(i)))),
                Part::Steps(a, b) => out.extend((a..b).map(|i| ("row of steps", i as usize))),
                other => out.push((other.name(), 0)),
            }
        }
    }
    out.sort();
    out
}

fn check(city: &City, (w, h): (u32, u32), steps: u8) {
    let mut buf = vec![0u32; (w * h) as usize];
    let fb = fb(&mut buf, w, h);
    let say = format!("{w}x{h} size {steps}");
    assert!(!frame::fits(&fb), "{say}: fits as it stands");
    let pages = frame::pages(&fb, city);
    let bottom = frame::bottom(w, h);
    let goal = pages.iter().flatten().filter_map(|&(p, ..)| match p {
        Part::Head(_, b) => Some(b),
        _ => None,
    });
    let goal = goal.max().expect("the goal on a page");
    let mut want: Vec<(&str, usize)> = (0..goal).map(|i| ("goal", i)).collect();
    want.extend((0..4).map(|i| ("agent", i)));
    let rows = pipeline::rows(&fb, w - 2 * margin()) as usize;
    want.extend((0..rows).map(|i| ("row of steps", i)));
    want.extend(["what is happening", "the code", "the tests"].map(|n| (n, 0)));
    want.sort();
    assert_eq!(shown(&pages), want, "{say}: a part on no page, or on two");
    for (i, page) in pages.iter().enumerate() {
        for (j, &(a, y, height)) in page.iter().enumerate() {
            assert!(y >= margin(), "{say} page {i}: {a:?} above the margin");
            assert!(y + height <= bottom, "{say} page {i}: {a:?} {y}+{height} over {bottom}");
            for &(b, z, other) in &page[j + 1..] {
                assert!(y + height <= z || z + other <= y, "{say} page {i}: {a:?} meets {b:?}");
            }
        }
        if pages.len() > 1 {
            let note = frame::note(&fb, &pages, i);
            let next = &pages[(i + 1) % pages.len()];
            assert!(note.contains("Page Down"), "{say}: {note}");
            let room = (w - 2 * margin() - px(20)) as i32;
            assert!(fb.measure_ttf(&note, small()) <= room, "{say}: {note} is cut");
            assert!(
                next.iter().all(|(p, ..)| note.contains(p.name())) || note.ends_with("the next")
            );
        }
    }
    let inner = w - 2 * margin();
    let k = pipeline::per_row(&fb, inner);
    assert!(k < 5, "{say}: five steps in a row at a large size");
}

fn frame_of(city: &City, page: i32) -> Vec<u32> {
    let (w, h) = (1280, 720);
    let mut px = vec![0xFF00_0000u32; (w * h) as usize];
    let mut fb = fb(&mut px, w, h);
    // The look the City opens in (app.rs), named in the keys under the slider.
    let hud = Hud { mode: Mode::Work, page, look: "ASCII city", ..Hud::new() };
    let live = slider(city, Playhead::Live);
    hud::paint(&mut fb, &hud, &Stats::of(city), city, &live, None, 0);
    px
}

fn digest(px: &[u32]) -> String {
    let mut hash = Sha256::new();
    px.iter().for_each(|p| hash.update(&p.to_le_bytes()));
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The shipped run's first page at 1280x720 at Larger, Very large and Largest.
const GOLDEN: [&str; 3] = [
    "926fa7c27a17d10d6ec4108faee256fac590312489952b0dd464cf3ebb51e0fe",
    "d805e43b533562f172474b2ecd9107bcce198704a316f4a0dc92ad38d4e6ac76",
    "fa8b8385773f3afe8eb616f182f6c9122434d18e4fe6d4acf9ca4eace67a163d",
];

const ALONE: &str = "CITY_WORK_PAGES_ALONE";

#[test]
fn at_a_large_text_size_the_work_view_gives_way_to_pages() {
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().expect("the test binary's path");
        let name = "work_pages::at_a_large_text_size_the_work_view_gives_way_to_pages";
        let run = Command::new(me).args([name, "--exact"]).env(ALONE, "1").output();
        let run = run.expect("the test binary runs again");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    let run =
        [3usize, 20, 60, usize::MAX].map(|n| replay_to(PALINDROME, n).expect("the run reads"));
    // At the usual size every part stands where it always has.
    set_steps(1);
    for (w, h, quarters) in [(1280u32, 720u32, 4), (1918, 976, 4), (3840, 2160, 8)] {
        set_scale(quarters);
        let mut px = vec![0u32; (w * h) as usize];
        assert!(frame::fits(&fb(&mut px, w, h)), "{w}x{h} gave way at the usual size");
        assert_eq!(pipeline::per_row(&fb(&mut px, w, h), w - 2 * margin()), 5);
    }
    set_scale(4);
    let mut sums = Vec::new();
    for steps in LARGE {
        set_steps(steps);
        for city in &run {
            // The window the City opens in, and narrower and shorter ones.
            for size in [(1280, 720), (1024, 768), (960, 1080), (800, 600), (640, 720)] {
                check(city, size, steps);
            }
        }
        let shipped = &run[3];
        let first = frame_of(shipped, 0);
        super::png::save(&format!("city_work_pages_size{steps}_1280x720"), &first, 1280);
        sums.push(digest(&first));
        assert_ne!(first, frame_of(shipped, 1), "size {steps}: page two is page one");
        let mut px = vec![0u32; 1280 * 720];
        let n = frame::pages(&fb(&mut px, 1280, 720), shipped).len() as i32;
        assert_eq!(first, frame_of(shipped, n), "size {steps}: round the pages");
    }
    set_steps(1);
    assert_eq!(sums, GOLDEN.map(String::from).to_vec(), "the three frames");
}
