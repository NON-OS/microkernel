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
//! The Agora panel over the city: the address to give out, the gate open
//! and closed, the peers with a visit part proven and one refused, and a
//! message being written.

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Playhead;
use nonos_city::{render, Frame, Stats};

use super::city::hud::{self, AgoraView, Hud, PeerLine};
use super::png;
use super::shots::slider;

#[test]
fn the_agora_panel_shows_the_address_the_gate_and_the_peers() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let peers = vec![
        PeerLine { name: "harbour city".into(), records: 812, proven: Some(512), refused: false },
        PeerLine { name: String::new(), records: 40, proven: None, refused: true },
        PeerLine { name: "hill".into(), records: 9, proven: None, refused: false },
    ];
    let address = Some("3c".repeat(96));
    let mut seen = Vec::new();
    for (open, draft, name) in
        [(true, None, "open"), (false, Some("the harbour is open"), "drafting")]
    {
        let view = AgoraView {
            address: address.clone(),
            status: "On the mixnet",
            open,
            peers: &peers,
            picked: 0,
            draft,
            page: 0,
        };
        let mut px = vec![0u32; 1280 * 720];
        render(&city, city.t_ms, &mut Frame::new(&mut px, 1280, 1280, 720).unwrap());
        let mut fb = PaintBuffer { pixels: &mut px, stride_words: 1280, width: 1280, height: 720 };
        hud::paint(
            &mut fb,
            &Hud::new(),
            &Stats::of(&city),
            &city,
            &slider(&city, Playhead::Live),
            Some(&view),
            0,
        );
        assert!(!seen.contains(&px), "{name}");
        png::save(&format!("city_hud_agora_{name}_1280x720"), &px, 1280);
        seen.push(px);
    }
}
