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

//! The Agora panel where the window has no room for the address with the
//! peers (hud/agora.rs): below 960x720 at the largest sizes the address
//! stands on the panel's second page, the first page says in words that it
//! is there and which key shows it, and the second says which key returns.
//! Page Down and Page Up turn them while the panel is open (square.rs). At
//! 960x720 the panel stands whole. Frames of both pages at 800x600 and of
//! the whole panel at 960x720, at Largest, are held to one SHA-256 each. The
//! text size is per process, so the test runs itself again in a process of
//! its own.

use std::process::Command;

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Playhead;
use nonos_city::{render, Frame, Stats};
use nonos_hash::Sha256;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::ttf::text_scale::set_steps;

use super::city::hud::agora::{self, AgoraView, PeerLine};
use super::city::hud::{self, Hud};
use super::city::mode::{on_key, Action, Mode};
use super::png;
use super::shots::slider;

fn frame(w: u32, h: u32, page: u8) -> Vec<u32> {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let peers: Vec<PeerLine> = (0..5)
        .map(|i| PeerLine { name: format!("city {i}"), records: 9, proven: None, refused: false })
        .collect();
    let view = AgoraView {
        address: Some("3c".repeat(96)),
        status: "On the mixnet",
        open: true,
        peers: &peers,
        picked: 1,
        draft: None,
        page,
    };
    let mut px = vec![0u32; (w * h) as usize];
    render(&city, city.t_ms, &mut Frame::new(&mut px, w as usize, w, h).unwrap());
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let hud = Hud { mode: Mode::Watch, look: "ASCII city", ..Hud::new() };
    let live = slider(&city, Playhead::Live);
    hud::paint(&mut fb, &hud, &Stats::of(&city), &city, &live, Some(&view), 0);
    let at = agora::place(w, h, &view);
    assert_eq!(at.apart > 0, (w, h) == (800, 600), "{w}x{h}: where the address stands");
    png::save(&format!("city_hud_agora_apart_{w}x{h}_page{page}"), &px, w);
    px
}

fn digest(px: &[u32]) -> String {
    let mut hash = Sha256::new();
    px.iter().for_each(|p| hash.update(&p.to_le_bytes()));
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// At Largest: 800x600 the peers, 800x600 the address, 960x720 the panel whole.
const GOLDEN: [&str; 3] = [
    "50be7da40240cf12cff52eaef62d0774e4812da0cd059d8a0355b585dc88c2cf",
    "dabcdcf2d49e0606ea9c0b2cc24032130ca01c0e9787679a10d2c2cb32e85c6f",
    "c5818995aecc2d9ad4e219cffaf2bff8af3eb8d6060da6ee2a5053263b287c09",
];

const ALONE: &str = "CITY_AGORA_APART_ALONE";

#[test]
fn below_960x720_the_agora_address_stands_on_a_second_page() {
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().expect("the test binary's path");
        let name = "agora_apart::below_960x720_the_agora_address_stands_on_a_second_page";
        let run = Command::new(me).args([name, "--exact"]).env(ALONE, "1").output();
        let run = run.expect("the test binary runs again");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    // Page Down and Page Up are the keys the panel turns its pages by.
    use nonos_app_skeleton::{KEY_PAGE_DOWN, KEY_PAGE_UP};
    assert_eq!(on_key(Mode::Watch, KEY_PAGE_DOWN), Action::Page(1));
    assert_eq!(on_key(Mode::Watch, KEY_PAGE_UP), Action::Page(-1));
    assert!(agora::APART.contains("Page Down") && agora::BACK.contains("Page Up"));
    set_scale(4);
    set_steps(7);
    let peers = frame(800, 600, 0);
    let address = frame(800, 600, 1);
    assert_ne!(peers, address, "the second page is the first");
    let whole = frame(960, 720, 0);
    assert_eq!(whole, frame(960, 720, 1), "a whole panel has no second page");
    set_steps(1);
    let sums = [peers, address, whole].map(|px| digest(&px));
    assert_eq!(sums.to_vec(), GOLDEN.map(String::from).to_vec(), "the three frames");
}
