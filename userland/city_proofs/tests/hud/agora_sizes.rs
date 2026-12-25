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

//! The Agora panel at every text size (hud/agora.rs). It stands clear of
//! the slider and the keys under it, rising where the text is large and
//! then showing fewer peers at a time; its list follows the picked peer, so
//! each of up to PEERS_MAX peers can be seen, and where it shows only some
//! its foot says which. Every line it draws fits inside it. At the usual
//! size, with eight peers or fewer, it stands where it always has. Three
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

use super::city::hud::agora::{self, AgoraView, PeerLine};
use super::city::hud::keys;
use super::city::hud::room::floor;
use super::city::hud::style::{margin, pad, px, small};
use super::city::hud::words::lines;
use super::city::hud::{self, Hud};
use super::png;
use super::shots::slider;

/// As many peers as the Agora keeps (city_agora PEERS_MAX).
const MOST: usize = 32;

/// Names as long as a peer may give (city_agora NAME_MAX, 48 bytes): wide
/// letters with no space, and words.
const LONG: [&str; 2] = [
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW",
    "the harbour city of the long northern shore wal",
];

fn peer(i: usize) -> PeerLine {
    match i % 5 {
        3 => PeerLine {
            name: LONG[0].into(),
            records: 4_000_000,
            proven: Some(3_999_999),
            refused: false,
        },
        4 => PeerLine { name: LONG[1].into(), records: 77, proven: None, refused: true },
        0 => PeerLine {
            name: format!("harbour city {i}"),
            records: 812,
            proven: Some(512),
            refused: false,
        },
        1 => PeerLine { name: String::new(), records: 40, proven: None, refused: true },
        _ => PeerLine { name: format!("hill {i}"), records: 9, proven: None, refused: false },
    }
}

/// The address as the Agora gives it: 96 bytes in hex.
const ADDRESS: usize = 192;

fn view(peers: &[PeerLine], picked: usize) -> AgoraView<'_> {
    AgoraView {
        address: Some("3c".repeat(ADDRESS / 2)),
        status: "On the mixnet",
        open: true,
        peers,
        picked,
        draft: None,
        page: 0,
    }
}

fn check(w: u32, h: u32, steps: u8) {
    let say = format!("{w}x{h} size {steps}");
    let mut buf = vec![0u32; (w * h) as usize];
    let fb = PaintBuffer { pixels: &mut buf, stride_words: w, width: w, height: h };
    let all: Vec<PeerLine> = (0..MOST).map(peer).collect();
    for peers in [0, 1, 3, 8, 9, MOST] {
        let at = agora::place(w, h, &view(&all[..peers], 0));
        let say = format!("{say}, {peers} peers");
        assert!(at.width + 2 * margin() <= w, "{say}: the panel is wider than the window");
        let inner = (at.width - 2 * pad()) as i32;
        let fits = |text: &str| fb.measure_ttf(text, small()) <= inner;
        let acts = lines(agora::ACTS, inner);
        assert!(acts.iter().all(|l| fits(l)), "{say}: {acts:?}");
        assert!(fits("No peer yet: P pastes an address"), "{say}");
        assert!(fits(agora::LABEL), "{say}");
        for i in 0..5 {
            let lines = agora::peer_lines(&peer(i), inner);
            assert!(lines.iter().all(|l| fits(l)), "{say}: {lines:?}");
            let joined: String = lines.concat().split_whitespace().collect();
            let want: String = agora::peer_line(&peer(i)).split_whitespace().collect();
            assert_eq!(joined, want, "{say}: a peer's words lost");
        }
        for draft in ["", "the harbour is open", &"open the harbour gate now ".repeat(36)] {
            let line = agora::draft_line(draft, inner);
            assert!(fits(&line), "{say}: {line}");
            let shown = line.trim_start_matches("To the picked city: ").trim_end_matches('_');
            let tail = shown.trim_start_matches("...");
            assert!(draft.ends_with(tail), "{say}: {line}");
            let at = draft.len() - tail.len();
            assert!(at == 0 || draft[..at].ends_with(' '), "{say}: a word cut in {line}");
            assert_eq!(at > 0, shown.starts_with("..."), "{say}: {line}");
        }
        let line = "0".repeat(at.per_line);
        assert!(fb.measure_ttf_mono(&line, small()) <= inner, "{say}: an address line is cut");
        let whole = at.apart > 0 || at.per_line * at.address_lines >= ADDRESS;
        assert!(whole, "{say}: the address is not all shown");
        assert!(at.rows >= 1 && at.y >= margin(), "{say}");
        let bottom = at.y + agora::height(&at);
        let keys_top = h - margin() - px(keys::band(w));
        assert!(bottom <= keys_top, "{say}: {bottom} meets the keys at {keys_top}");
        if w >= 960 && h >= 720 {
            assert_eq!(at.apart, 0, "{say}: the address stood apart");
        }
        if at.apart > 0 {
            // The address on its own page: there whole, every line inside.
            let page = agora::address_page(&at, &"3c".repeat(ADDRESS / 2));
            assert!(page.y + page.height <= keys_top, "{say}: the address page meets the keys");
            assert_eq!(page.address.concat(), "3c".repeat(ADDRESS / 2), "{say}");
            let mono = |t: &String| fb.measure_ttf_mono(t, small()) <= inner;
            assert!(page.address.iter().all(mono), "{say}: an address line is cut");
            assert!(page.label.iter().chain(&page.back).all(|l| fits(l)), "{say}");
            assert!(lines(agora::APART, inner).iter().all(|l| fits(l)), "{say}");
        }
        if w >= 1280 {
            assert!(bottom <= floor(w, h), "{say}: {bottom} meets the slider at {}", floor(w, h));
        }
        let heights: Vec<usize> =
            all[..peers].iter().map(|p| agora::peer_lines(p, inner).len()).collect();
        for picked in 0..peers.max(1) {
            let (first, shown) = agora::window(&heights, at.rows, picked);
            if peers > 0 {
                assert!(first <= picked && picked < first + shown, "{say}: peer {picked} unseen");
                assert!(first + shown <= peers, "{say}: past the last peer");
                let used: usize = heights[first..first + shown].iter().sum();
                assert!(used <= at.rows, "{say}: {used} lines in a list of {}", at.rows);
            }
            let keys = agora::keys(peers, shown, first);
            assert!(lines(&keys, inner).iter().all(|l| fits(l)), "{say}: {keys}");
            assert_eq!(peers > shown, keys.contains(" of "), "{say}: {keys}");
        }
    }
}

fn frame(steps: u8) -> Vec<u32> {
    set_steps(steps);
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let peers: Vec<PeerLine> = (0..12).map(peer).collect();
    let view = view(&peers, 10);
    let mut px = vec![0u32; 1280 * 720];
    render(&city, city.t_ms, &mut Frame::new(&mut px, 1280, 1280, 720).unwrap());
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: 1280, width: 1280, height: 720 };
    let hud = Hud { look: "ASCII city", ..Hud::new() };
    let live = slider(&city, Playhead::Live);
    hud::paint(&mut fb, &hud, &Stats::of(&city), &city, &live, Some(&view), 0);
    px
}

fn digest(px: &[u32]) -> String {
    let mut hash = Sha256::new();
    px.iter().for_each(|p| hash.update(&p.to_le_bytes()));
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Twelve peers, the eleventh picked, at Larger, Very large and Largest.
const GOLDEN: [&str; 3] = [
    "c88c555b9e3542f0ab9a90f19b69fa92eec0bac3eab179ad8cafdaef74bd9b3e",
    "7eaa00c83864dcedfe0ae009c35089e3783098608a8dfcaee27e0efc43c57ce5",
    "b6c391117b85284c20f6d856b03a2f80d62bb8e7af0b657735b14168b113ea59",
];

const ALONE: &str = "CITY_AGORA_SIZES_ALONE";

#[test]
fn the_agora_panel_stands_clear_of_the_slider_and_shows_every_peer() {
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().expect("the test binary's path");
        let name = "agora_sizes::the_agora_panel_stands_clear_of_the_slider_and_shows_every_peer";
        let run = Command::new(me).args([name, "--exact"]).env(ALONE, "1").output();
        let run = run.expect("the test binary runs again");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    set_scale(4);
    for steps in 0..8u8 {
        set_steps(steps);
        for (w, h) in [(640, 720), (800, 600), (960, 1080), (1024, 768), (1280, 720), (1920, 1080)]
        {
            check(w, h, steps);
        }
    }
    // At the usual size the panel stands where it always has.
    set_steps(1);
    let all: Vec<PeerLine> = (0..8).map(peer).collect();
    for peers in [0, 3, 8] {
        let at = agora::place(1280, 720, &view(&all[..peers], 0));
        assert_eq!((at.y, at.width, at.rows), (margin() + px(104), px(420), peers.clamp(1, 8)));
    }
    let mut sums = Vec::new();
    for steps in [5, 6, 7] {
        let px = frame(steps);
        png::save(&format!("city_hud_agora_size{steps}_1280x720"), &px, 1280);
        sums.push(digest(&px));
    }
    set_steps(1);
    assert_eq!(sums, GOLDEN.map(String::from).to_vec(), "the three frames");
}
