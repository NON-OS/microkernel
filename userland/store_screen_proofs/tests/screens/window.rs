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

//! The catalogue with a listing selected, one with gates refused, an empty
//! catalogue, and a review being written, each drawn at the scale of a
//! 1080p, 1440p and 2160p panel (5, 6 and 8 quarters, as the shell picks
//! them).

use nonos_app_skeleton::PaintBuffer;
use nonos_market_proto::bond_code::BondCode;
use nonos_market_proto::{App, Readiness};
use nonos_toolkit::design::scale::{scale, set_scale};
use store_screen_proofs::store::draft::Draft;
use store_screen_proofs::store::listing::Listing;
use store_screen_proofs::store::progress::Progress;
use store_screen_proofs::store::state::State;
use store_screen_proofs::store::ui::frame;
use store_screen_proofs::store::ui::metrics::{WIN_H, WIN_W};

use crate::golden::check;
use crate::shot::Shot;

const SCALES: [u32; 3] = [5, 6, 8];

fn listing(id: &str, name: &str, (publisher, about): (&str, &str), gates: [bool; 11]) -> Listing {
    let mut l = Listing::new(id.into(), [7; 32], name.into(), gates.iter().all(|&g| g));
    l.known.detail = Some(App {
        name: name.into(),
        publisher: publisher.into(),
        publisher_key: [9; 32],
        description: about.into(),
        releases: 1,
    });
    l.known.described = true;
    l.known.readiness =
        Some(Readiness { install_ready: l.ready, gates, bond: BondCode::NotNeeded });
    l
}

fn catalogue(selected: usize) -> State {
    let mut s = State::new();
    s.loaded = true;
    let mut refused = [true; 11];
    refused[3] = false;
    refused[5] = false;
    s.listings = vec![
        listing(
            "nonos.calculator",
            "Calculator",
            ("NONOS", "Sums kept on this machine only."),
            [true; 11],
        ),
        listing(
            "community.notes",
            "Notes",
            ("notes-dev", "Plain notes, saved to the home folder."),
            refused,
        ),
        listing("linux.htop", "htop", ("Debian", "An interactive process viewer."), [true; 11]),
    ];
    s.cursor = selected;
    s
}

/// The installed calculator with a review being written: four stars, words.
fn reviewing() -> State {
    let mut s = catalogue(0);
    s.listings[0].progress = Progress::Installed;
    let text = b"Fast, and it keeps nothing once closed.".to_vec();
    s.draft = Some(Draft { listing: s.listings[0].id.clone(), stars: Some(4), text });
    s
}

fn shot(state: &mut State, quarters: u32) -> Shot {
    set_scale(quarters);
    let (w, h) = (scale().px(WIN_W), scale().px(WIN_H));
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    frame(state, &mut fb);
    Shot { w, h, px }
}

/* One test: the scale is one setting for the process. */
#[test]
fn the_agora_window_matches_its_goldens_at_each_scale() {
    for q in SCALES {
        check("store_01_ready", &shot(&mut catalogue(0), q));
        check("store_02_refused", &shot(&mut catalogue(1), q));
        check("store_03_empty", &shot(&mut State::new(), q));
        check("store_04_review", &shot(&mut reviewing(), q));
    }
    named_before_install();
}

/// A listing whose name is longer than the pane is wide, at the window's
/// size and at its least size, at the usual and the largest Text size: the
/// name is drawn whole and Install may ask; in a window too low to show it,
/// Install asks for nothing and says why.
fn named_before_install() {
    use nonos_toolkit::ttf::text_scale::set_steps;
    use store_screen_proofs::store::install::{ask, Asked};
    use store_screen_proofs::store::ui::detail::named;
    use store_screen_proofs::store::ui::metrics::LEAST;
    let long = "linux-system-monitor-with-a-very-long-package-name and its plugins";
    let mut s = catalogue(2);
    s.listings[2].name = long.into();
    set_scale(5);
    for (w, h) in [(WIN_W, WIN_H), LEAST] {
        let (w, h) = (scale().px(w), scale().px(h));
        for steps in [1, 7] {
            set_steps(steps);
            let mut px = vec![0u32; (w * h) as usize];
            frame(
                &mut s,
                &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h },
            );
            assert!(named(), "{w}x{h} at text step {steps}: the name is not shown whole");
        }
    }
    let (w, h) = (scale().px(LEAST.0), 60);
    let mut px = vec![0u32; (w * h) as usize];
    frame(&mut s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    assert!(!named(), "a name squeezed out of sight counts as shown");
    assert!(ask(&s) == Asked::Unseen, "Install asked for a listing not shown by name");
    set_steps(1);
    set_scale(4);
}
