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

//! The City on a 1024x768 screen with no GPU, the firmware's framebuffer
//! alone, where the City's window takes the whole canvas at the usual scale,
//! at the largest text size: each mode, the legend, the recordings, a
//! receipt and the Agora, every word of each drawn whole. That no word is
//! cut there at any text size the size tests hold, which take 1024x768
//! among their windows (give_way.rs, work_pages.rs, recordings_sizes.rs,
//! fault_sizes.rs, tile_sizes.rs, agora_sizes.rs). The nine frames are held
//! to one SHA-256 each. The text size is per process, so the test runs
//! itself again in a process of its own.

use std::process::Command;

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Playhead;
use nonos_city::{render, Frame, Stats};
use nonos_hash::Sha256;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::ttf::text_scale::set_steps;

use super::city::hud::{self, AgoraView, Hud, PeerLine};
use super::city::mode::Mode;
use super::png;
use super::shots::slider;

const W: u32 = 1024;
const H: u32 = 768;

/// The longest name of a look, so the keys under the slider are their
/// widest.
const LOOK: &str = "Neon megacity";

fn views() -> Vec<(&'static str, Hud, bool)> {
    let at = |mode| Hud { mode, look: LOOK, ..Hud::new() };
    let names = vec![String::from("3f2a91c0aa.nevl"), String::from("77e0b1d2bb.nevl")];
    vec![
        ("work", at(Mode::Work), false),
        ("watch", at(Mode::Watch), false),
        ("command", Hud { picked: 3, ..at(Mode::Command) }, false),
        ("spectate", at(Mode::Spectate), false),
        ("street", at(Mode::Street), false),
        ("legend", Hud { legend: true, ..at(Mode::Watch) }, false),
        (
            "recordings",
            Hud {
                recordings: Some((names, 1)),
                replaying: Some(String::from("77e0b1d2bb.nevl")),
                ..at(Mode::Work)
            },
            false,
        ),
        ("receipt", Hud { receipt: Some(0), ..at(Mode::Work) }, false),
        ("agora", at(Mode::Work), true),
    ]
}

fn digest(px: &[u32]) -> String {
    let mut hash = Sha256::new();
    px.iter().for_each(|p| hash.update(&p.to_le_bytes()));
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The nine views, in the order of `views`, at the largest text size.
const GOLDEN: [&str; 9] = [
    "d5cc393d4f90d86ce9d771e20bbbef6615e31645ed064b226c20a78bbf0f054a",
    "3b12ff2ec31cb0108a09493c23df7420707bda4499e65e723dabceda865a1f52",
    "32205fb99862edfdccc6ee0043e58775644117d03c8347e4ab48b3f970835100",
    "1a943acba839597ccc5a2159bf6de29a87baeb07095685af62d64dc15ec4f459",
    "8423306b4914475c0c5579b0a739315cd2a7ba45f6a9371f54d33ed0b31f7fbf",
    "42ccc7548527516e57f1a36a1aaac24a5d33dd72697934704ddf6914118cd6b3",
    "10008b3fb885d9213d6baac34caadf2ef95ece31379b177c67e32de41c57a0d1",
    "edf7e062f84954a85ea4918dd0b0816bde76f19ad979fa84a1e3e518d366ef29",
    "0c3573d9abc5641236244e7f6614bd3f872ccf558aac0a7f1aa8fb264521a362",
];

const ALONE: &str = "CITY_FRAMEBUFFER_ALONE";

#[test]
fn on_a_1024x768_framebuffer_at_the_largest_size_every_view_matches_its_golden() {
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().expect("the test binary's path");
        let name = "framebuffer::on_a_1024x768_framebuffer_at_the_largest_size_every_view_matches_its_golden";
        let run = Command::new(me).args([name, "--exact"]).env(ALONE, "1").output();
        let run = run.expect("the test binary runs again");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    set_scale(4);
    set_steps(7);
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let peers = vec![PeerLine {
        name: "harbour city".into(),
        records: 812,
        proven: Some(512),
        refused: false,
    }];
    let address = Some("3c".repeat(96));
    let mut sums = Vec::new();
    for (name, hud, agora) in views() {
        let view = AgoraView {
            address: address.clone(),
            status: "On the mixnet",
            open: true,
            peers: &peers,
            picked: 0,
            draft: None,
            page: 0,
        };
        let mut px = vec![0u32; (W * H) as usize];
        render(&city, city.t_ms, &mut Frame::new(&mut px, W as usize, W, H).unwrap());
        let mut fb = PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: H };
        let live = slider(&city, Playhead::Live);
        hud::paint(&mut fb, &hud, &Stats::of(&city), &city, &live, agora.then_some(&view), 0);
        png::save(&format!("city_framebuffer_{name}_largest_1024x768"), &px, W);
        sums.push(digest(&px));
    }
    set_steps(1);
    assert_eq!(sums, GOLDEN.map(String::from).to_vec(), "the nine frames");
}
