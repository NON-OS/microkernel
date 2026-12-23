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

//! Every review that signs, at every Text size: whenever its button takes
//! a press, the amount, the receiver and the most it can cost stand over
//! the buttons, scrolled or not. In a window too low for them the button
//! waits until each has been on the screen, and again after a change.

use nonos_app_skeleton::{InputEvent, InputKind, PaintBuffer};
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::ttf::text_scale::set_steps;
use wallet_screen_proofs::wallet::event::hold_sign::stopped;
use wallet_screen_proofs::wallet::event::on_event;
use wallet_screen_proofs::wallet::paint::paint;
use wallet_screen_proofs::wallet::screen::hits::{self, Press};
use wallet_screen_proofs::wallet::screen::side::pinned::{all_seen, waits};
use wallet_screen_proofs::wallet::send::Draft;
use wallet_screen_proofs::wallet::state::State;

use crate::shot::Shot;
use crate::sides::USUAL;

/// A window lower than the wallet asks for.
const LOW: u32 = 330;

type Change = fn(&mut State);

/// A review: its name, how its state is made, and what changes its amount, its
/// receiver and its cost alone.
struct Case {
    name: &'static str,
    make: fn() -> State,
    changes: [Change; 3],
}

fn draw(state: &State, h: u32, steps: u8) -> Shot {
    set_scale(4);
    set_steps(steps);
    let mut px = vec![0u32; (1280 * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: 1280, width: 1280, height: h };
    paint(state, &mut fb);
    set_steps(USUAL);
    Shot { w: 1280, h, px }
}

/// The rectangle that takes the press that signs, if any does.
fn signs() -> Option<nonos_toolkit::widgets::Rect> {
    (0..hits::count()).filter_map(hits::nth).find(|(p, _)| *p == Press::Footer(0)).map(|(_, r)| r)
}

fn wheel(state: &mut State, notches: i32) {
    let e = InputEvent {
        kind: InputKind::Wheel,
        flags: 0,
        code: 0,
        x: 900,
        y: 200,
        delta_x: 0,
        delta_y: -notches,
        timestamp_ns: 0,
    };
    on_event(state, e);
}

fn pay(s: &mut State) -> &mut Draft {
    s.send.draft.as_mut().expect("a payment under review")
}

fn call(s: &mut State) -> &mut Draft {
    s.shield_ui.flow.draft.as_mut().expect("a call under review")
}

fn cases() -> Vec<Case> {
    let public: [Change; 3] =
        [|s| pay(s).amount += 1, |s| pay(s).recipient[9] ^= 1, |s| pay(s).max_fee += 1];
    let dearer: Change = |s| call(s).max_fee += 1;
    let withdraw: fn() -> State = || {
        let mut s = crate::private_states::review();
        s.shield_ui.flow.kind = wallet_screen_proofs::wallet::state::shield_ui::Kind::Withdraw;
        s.shield_ui.flow.receiver = [0x61; 20];
        s
    };
    let insert: fn() -> State = || {
        let mut s = crate::private_states::review();
        s.shield_ui.flow.kind = wallet_screen_proofs::wallet::state::shield_ui::Kind::Insert;
        s
    };
    let more: Change = |s| s.shield_ui.flow.base += 1;
    let private: Change = |s| s.shield_ui.flow.to.replace_range(300..301, "q");
    let contract: Change = |s| call(s).to[9] ^= 1;
    let deposit = [more, contract, dearer];
    vec![
        Case { name: "payment", make: crate::send_states::review, changes: public },
        Case { name: "token payment", make: crate::send_states::review_nox, changes: public },
        Case {
            name: "private payment",
            make: crate::private_states::review,
            changes: [more, private, dearer],
        },
        Case {
            name: "withdrawal",
            make: withdraw,
            changes: [more, |s| s.shield_ui.flow.receiver[9] ^= 1, dearer],
        },
        Case { name: "insert", make: insert, changes: [|s| call(s).value += 1, contract, dearer] },
        Case { name: "approval", make: || crate::pool_forms::nox_call(0), changes: deposit },
        Case { name: "deposit", make: || crate::pool_forms::nox_call(1), changes: deposit },
    ]
}

/// What each change does to the state shows between the end of the content
/// and the button, whatever the scroll.
fn stands(case: &Case, steps: u8) {
    let name = case.name;
    for notches in [0, 50] {
        let mut state = (case.make)();
        draw(&state, 720, steps);
        wheel(&mut state, notches);
        let was = draw(&state, 720, steps);
        let button = signs().unwrap_or_else(|| panic!("{name} at {steps} does not sign"));
        let under = hits::scroll_bounds().1;
        for (i, change) in case.changes.iter().enumerate() {
            let mut other = (case.make)();
            other.scroll = state.scroll;
            change(&mut other);
            let now = draw(&other, 720, steps);
            let rows = (under * 1280) as usize..(button.y * 1280) as usize;
            let shows = was.px[rows.clone()] != now.px[rows];
            assert!(shows, "{name} at {steps}, scrolled {notches}: change {i} is out of sight");
        }
    }
}

/// A window with no room for the three: nothing signs until they were seen.
fn waits_to_be_seen(case: &Case, steps: u8) {
    let (name, mut state) = (case.name, (case.make)());
    draw(&state, LOW, steps);
    if !waits() {
        return assert!(signs().is_some(), "{name} at {steps}");
    }
    assert!(signs().is_none() && stopped(&state), "{name} at {steps} signs unseen");
    for _ in 0..80 {
        wheel(&mut state, 1);
        draw(&state, LOW, steps);
    }
    assert!(!waits() && signs().is_some(), "{name} at {steps} never signs");
    (case.changes[1])(&mut state);
    draw(&state, LOW, steps);
    assert!(waits() && signs().is_none(), "{name} at {steps}: another receiver unseen");
}

pub fn pins_all() {
    assert!(all_seen(0b111, 3) && !all_seen(0b101, 3) && !all_seen(u32::MAX, 32));
    for steps in 0..=7 {
        for case in cases() {
            stands(&case, steps);
            waits_to_be_seen(&case, steps);
        }
    }
    let first = &cases()[0];
    draw(&(first.make)(), LOW, 7);
    assert!(waits(), "the largest words have no room in a low window");
    draw(&(first.make)(), 720, USUAL);
    assert!(!waits());
}
