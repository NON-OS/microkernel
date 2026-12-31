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

//! The wallet on the right half of the screen, as it opens beside the
//! Terminal: the content area a half gives the window on a 1366x768, a 1080p
//! and a 2160p screen, with no dock band, at home in either wallet and with a
//! payment being written. Its least size fits each half, so it asks for
//! one. Drawn from the one test that holds the scale.

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for, work_area};
use nonos_app_skeleton::runner::half_fit::{named_least, takes_half};
use nonos_app_skeleton::runner::snap_rule::{half, Side};
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::decorations::content_rect_at;
use wallet_screen_proofs::wallet::chain::NETWORKS;
use wallet_screen_proofs::wallet::paint::paint;
use wallet_screen_proofs::wallet::state::State;
use wallet_screen_proofs::wallet::theme::LEAST;

use crate::golden::check;
use crate::shot::Shot;
use crate::side_states::{private_home, public_home};

/// The screens a half is drawn on.
const SCREENS: [(u32, u32); 3] = [(1366, 768), (1920, 1080), (3840, 2160)];

/// The content area of a window on the right half of a `dw` by `dh` screen.
pub fn half_content(dw: u32, dh: u32) -> (u32, u32) {
    learn_display(dw, dh);
    let q = quarters_for(dw, dh);
    let (_, _, w, h) = half(Side::Right, work_area(dw, dh, 0), q);
    let c = content_rect_at(w, h, false, q);
    (c.w, c.h)
}

fn shot((dw, dh): (u32, u32), state: &State) -> Shot {
    let (w, h) = half_content(dw, dh);
    let mut px = vec![0u32; (w * h) as usize];
    paint(state, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    Shot { w, h, px }
}

pub fn check_halves() {
    for screen in SCREENS {
        let (dw, dh) = screen;
        half_content(dw, dh);
        assert!(takes_half(named_least(LEAST, dw, dh), dw, dh, 0), "{dw}x{dh}: no half");
        check("wallet_half_01_home_private", &shot(screen, &private_home()));
        check("wallet_half_02_home_public", &shot(screen, &public_home()));
        check("wallet_half_03_send_filled", &shot(screen, &crate::send_states::filled()));
        // The golden holds the networks of a release, as the full windows do.
        let settings = shot(screen, &crate::settings_states::settings());
        if NETWORKS.len() == 2 {
            check("wallet_half_04_settings", &settings);
        }
        check("wallet_half_05_receive_public", &shot(screen, &crate::receive_states::public()));
        check("wallet_half_06_receive_private", &shot(screen, &crate::receive_states::private()));
    }
}

/// A payment whose fee is more than a tenth of what it moves, on the form
/// and on its review, in either wallet.
fn dear() -> [(&'static str, State); 4] {
    let mut private = crate::private_states::filled();
    private.reads.fee_wei = 12_000_000_000;
    [
        ("send", crate::send_states::filled()),
        ("send private", private),
        ("review", crate::send_states::review()),
        ("review private", crate::private_states::review()),
    ]
}

/// At every half, at the usual and the largest Text size, each amber notice
/// of a payment is in sight whole, or the button that goes on is not drawn.
pub fn fee_notices_whole() {
    use nonos_toolkit::ttf::text_scale::set_steps;
    use wallet_screen_proofs::wallet::look::ink::AMBER;
    use wallet_screen_proofs::wallet::look::scroll::notices_whole;
    use wallet_screen_proofs::wallet::screen::hits::{placed, Press};
    for screen in SCREENS {
        for steps in [crate::sides::USUAL, 7] {
            for (name, state) in dear() {
                set_steps(steps);
                let drawn = shot(screen, &state);
                set_steps(crate::sides::USUAL);
                let at = format!("{name} at {screen:?}, text step {steps}");
                assert!(drawn.px.contains(&AMBER), "{at}: no notice of the fee");
                assert!(notices_whole() || !placed(Press::Footer(0)), "{at}: a notice is cut");
            }
        }
    }
    too_low();
}

/// A form in a window too low to hold the notice whole, in either wallet:
/// the button that goes on is not drawn and Enter does not take the form on.
fn too_low() {
    use nonos_app_skeleton::{InputEvent, InputKind, KEY_ENTER};
    use nonos_toolkit::ttf::text_scale::set_steps;
    use wallet_screen_proofs::wallet::event::on_event;
    use wallet_screen_proofs::wallet::look::scroll::notices_whole;
    use wallet_screen_proofs::wallet::screen::hits::{placed, Press};
    let (w, h) = (half_content(1366, 768).0, 240);
    let enter = InputEvent {
        kind: InputKind::KeyDown,
        flags: 0,
        code: KEY_ENTER,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    for (name, mut state) in dear().into_iter().take(2) {
        let mut px = vec![0u32; (w * h) as usize];
        set_steps(7);
        paint(&state, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
        set_steps(crate::sides::USUAL);
        assert!(!notices_whole(), "{name}: the notice fits a window {h} high");
        assert!(!placed(Press::Footer(0)), "{name}: offered on with the notice cut");
        let moved = |s: &State| {
            let ui = &s.shield_ui;
            (
                s.send.stage,
                s.failure,
                ui.failure.clone(),
                ui.waiting.is_some(),
                ui.flow.draft.is_some(),
            )
        };
        let before = moved(&state);
        on_event(&mut state, enter);
        assert_eq!(moved(&state), before, "{name}: Enter took the form on");
    }
}
