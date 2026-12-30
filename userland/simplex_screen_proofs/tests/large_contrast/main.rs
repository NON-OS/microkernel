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

//! The first screens of SimpleX at the largest Text size and in high
//! contrast: the name, no chats yet, a one-time invitation with its code,
//! and an open chat, each in a window full screen at 1080p and in one half
//! its width. Each card stands whole inside the pane, no way to begin is
//! shortened, the code keeps modules a camera can tell apart, and every
//! ink of the window reads at 7:1 on the card. Then each frame is held to
//! its golden. Its own binary: the scale, the Text size and the theme are
//! the process's. SETUP_GOLDEN=update refreshes the frames.

#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;
#[path = "../screens/states.rs"]
pub mod states;
#[path = "../../../theme_proofs/src/wcag.rs"]
pub mod wcag;

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::theme::{store, theme_of};
use nonos_toolkit::ttf::text_scale::{set_steps, step_count};
use simplex_screen_proofs::model::begin::WAYS;
use simplex_screen_proofs::model::says::NO_CHATS;
use simplex_screen_proofs::model::screen::Screen;
use simplex_screen_proofs::model::state::Model;
use simplex_screen_proofs::ui::fit::wrap;
use simplex_screen_proofs::ui::hit::{way_room, ways_at, ways_card, ways_words};
use simplex_screen_proofs::ui::metrics::{body_px, drawn, Metrics, PAD};
use simplex_screen_proofs::ui::paint::paint;
use simplex_screen_proofs::ui::paint_panel::{plan, MODULE_PX};
use simplex_screen_proofs::ui::sheet::card_at;
use simplex_screen_proofs::ui::theme::colors;
use simplex_screen_proofs::ui::view::View;

use golden::check;
use shot::Shot;

/// The AAA floor (WCAG 1.4.6) the high-contrast roles keep.
const AAA_FLOOR: f64 = 7.0;

/// The screens the window is full on, and the share of its width it takes:
/// 1080p, drawn one to one, and the denser two, drawn at their own scale.
/// The goldens are of the 1080p screen.
const SCREEN: (u32, u32) = (1920, 1080);
const SCREENS: [(u32, u32); 3] = [SCREEN, (2560, 1440), (3840, 2160)];
const SIZES: [(&str, u32); 2] = [("full", 1), ("half", 2)];

type Drawn = (&'static str, fn() -> Model);
const FIRST: [Drawn; 4] = [
    ("simplex_large_name", states::first_name),
    ("simplex_large_empty", states::first_empty),
    ("simplex_large_invite", states::first_invite),
    ("simplex_large_chat", states::chat_200),
];

/// The content of a window full on `screen`, or `share` of its width.
fn area((sw, sh): (u32, u32), share: u32) -> (u32, u32) {
    let c = content_rect_at(sw / share, sh, false, quarters_for(sw, sh));
    (c.w, c.h)
}

fn shot((w, h): (u32, u32), model: &Model) -> Shot {
    let mut px = vec![0u32; (w * h) as usize];
    let view = View::new(model, Screen::Chats, None);
    paint(&mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h }, &view);
    Shot { w, h, px }
}

/// The right pane of a window `w` wide: where it starts and how wide it is.
fn pane(m: Metrics, w: u32) -> (u32, u32) {
    let list = m.list_w(w);
    (list + 1, w - list - 1)
}

#[test]
fn the_first_screens_read_whole_at_the_largest_text_in_high_contrast() {
    learn_display(SCREEN.0, SCREEN.1);
    store::replace(theme_of(0, true));
    set_steps(step_count() - 1);
    let c = colors();
    for (what, ink) in
        [("text", c.text), ("secondary text", c.muted), ("accent text", c.accent_text)]
    {
        let r = wcag::ratio(ink, c.pane);
        assert!(r >= AAA_FLOOR, "{what} on the card reads at {r:.2}:1 in high contrast");
    }
    let at: Vec<u32> = SCREENS.iter().map(|&(w, h)| drawn(quarters_for(w, h))).collect();
    assert_eq!(at, [4, 5, 6], "1080p one to one, 1440p at 1.25, 4K at 1.5");
    for screen in SCREENS {
        learn_display(screen.0, screen.1);
        let m = Metrics::now();
        for (share_name, share) in SIZES {
            let size = format!("{share_name} of {}x{}", screen.0, screen.1);
            let (w, h) = area(screen, share);
            let (x, pw) = pane(m, w);
            for inner in [0, h / 2] {
                let (cx, _, cw, _) = card_at(m, x, pw, h, inner);
                assert!(
                    cx >= x + m.px(PAD) && cx + cw + m.px(PAD) <= x + pw,
                    "{size}: a card past its pane"
                );
            }
            let words = ways_words(m, pw, NO_CHATS);
            assert_eq!(words.join(" "), NO_CHATS, "{size}: the words above the ways are cut");
            let (_, top, _, tall) = ways_card(m, x, pw, h, words.len());
            assert!(top + tall <= h, "{size}: the ways to begin run off the window");
            for (&(_, _, rw, _), way) in ways_at(m, x, pw, h, words.len()).iter().zip(WAYS.iter()) {
                let lines = wrap(way.says, body_px(), way_room(m, rw, way.keys));
                assert!(lines.len() <= 2, "{size}: {:?} takes {} lines", way.says, lines.len());
                assert_eq!(lines.join(" "), way.says, "{size}: a way to begin is cut");
            }
            let Some(panel) = states::first_invite().panel else {
                panic!("the invitation state shows no panel");
            };
            let laid = plan(m, &panel, pw, h);
            assert!(laid.module >= MODULE_PX, "{size}: a module is {} pixels", laid.module);
            assert!(laid.link.len() >= 2, "{size}: the link has no line to know it by");
            let (_, top, _, tall) = card_at(m, x, pw, h, laid.tall);
            assert!(top + tall <= h, "{size}: the invitation runs off the window");
            if screen == SCREEN {
                for (name, state) in FIRST {
                    check(&format!("{name}_{share_name}"), &shot((w, h), &state()));
                }
            }
        }
    }
    store::replace(theme_of(0, false));
    set_steps(1);
}
