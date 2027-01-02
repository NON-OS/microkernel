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

//! One way of signing on every review: its button or Enter, held for
//! HOLD_MS with focus over the same thing. A click alone, a hold let go,
//! focus lost or anything changed under it signs nothing.

use nonos_app_skeleton::{InputEvent, InputKind, KEY_ENTER};
use wallet_screen_proofs::wallet::arm::look::Arm;
use wallet_screen_proofs::wallet::arm::on_show::on_show;
use wallet_screen_proofs::wallet::chain;
use wallet_screen_proofs::wallet::event::hold_sign::{begin_at, release, tick_at};
use wallet_screen_proofs::wallet::event::hold_why::{unsigned, Why};
use wallet_screen_proofs::wallet::event::on_event;
use wallet_screen_proofs::wallet::order::guard::poll::now;
use wallet_screen_proofs::wallet::order::terms::arming::{Guard, ARM_MS};
use wallet_screen_proofs::wallet::send::hold::HOLD_MS;
use wallet_screen_proofs::wallet::state::State;

use crate::pins::{cases, draw, sign, signs, Case};
use crate::sides::USUAL;

/// The review drawn and armed.
fn up(case: &Case) -> State {
    let mut s = (case.make)();
    let since = Some(now().saturating_sub(ARM_MS));
    s.arm = Arm { shown: on_show(&s), guard: Guard { drawn: true, since } };
    draw(&s, 720, USUAL);
    /* The shield service has its pool on Sepolia alone. */
    chain::pick(case.name.starts_with("service"));
    s
}

/// What a signature or its refusal leaves behind: on this host no keyring
/// answers, so a payment that was signed for says so.
fn acted(s: &State) -> bool {
    let publisher = s.publisher.sending.as_ref().is_some_and(|p| p.pressed);
    s.failure.is_some() || s.shield_ui.failure.is_some() || publisher
}

/// The window's own path, a click or Enter: here it never has focus.
fn alone(case: &Case) {
    let mut s = up(case);
    let at = signs(case.name).expect("a button");
    let event = |kind, code| InputEvent {
        kind,
        flags: 0,
        code,
        x: (at.x + 4) as i32,
        y: (at.y + 4) as i32,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    for (kind, code) in [(InputKind::ButtonDown, 0), (InputKind::KeyDown, KEY_ENTER)] {
        on_event(&mut s, event(kind, code));
        assert!(!acted(&s) && s.holding.is_none(), "{}: a press alone signs", case.name);
        assert!(s.status.starts_with(b"held back"), "{}", case.name);
        s.status = b"";
    }
}

fn holds(case: &Case) {
    alone(case);
    let (name, t) = (case.name, now());
    for press in [Some(sign(name)), None] {
        let mut s = up(case);
        begin_at(&mut s, press, false, t).expect("a press that signs");
        assert!(s.holding.is_none() && s.status.starts_with(b"held back"), "{name}: no focus");
        assert_eq!(s.unsigned, Some(Why::Early), "{name}");
        /* Let go early. */
        begin_at(&mut s, press, true, t).expect("a press that signs");
        assert!(s.holding.is_some() && !acted(&s), "{name}: a press only begins it");
        assert_eq!(s.unsigned, None, "{name}: a hold begun has nothing to say");
        assert!(tick_at(&mut s, true, t + HOLD_MS - 1) && s.holding.is_some(), "{name}");
        release(&mut s);
        assert!(!tick_at(&mut s, true, t + HOLD_MS) && !acted(&s), "{name}: let go");
        assert_eq!(s.unsigned, Some(Why::LetGo), "{name}");
        assert!(unsigned(&s).is_some() || on_show(&s).is_some_and(|w| !w.review()), "{name}");
        /* Focus lost under it. */
        begin_at(&mut s, press, true, t);
        tick_at(&mut s, false, t + HOLD_MS);
        assert!(s.holding.is_none() && !acted(&s), "{name}: focus lost");
        assert_eq!(s.unsigned, Some(Why::Focus), "{name}");
        /* Held to the end. */
        begin_at(&mut s, press, true, t);
        tick_at(&mut s, true, t + HOLD_MS);
        assert!(s.holding.is_none(), "{name}: one hold signs once");
        assert_eq!(s.unsigned, None, "{name}: signed");
        /* Buy asks the window manager for focus once more, and none answers. */
        assert!(acted(&s) || name == "purchase", "{name}: held, it signs");
    }
    for (i, change) in case.changes.iter().enumerate() {
        let mut s = up(case);
        begin_at(&mut s, None, true, t);
        change(&mut s);
        tick_at(&mut s, true, t + HOLD_MS);
        assert!(s.holding.is_none() && !acted(&s), "{name}: change {i} under the hold");
        assert!(s.unsigned.is_some(), "{name}: change {i} says why");
    }
}

/// A payment whose review can no longer be signed ends the hold under it.
fn stopped_under(change: fn(State) -> State) {
    let (all, t) = (cases(), now());
    let mut s = up(&all[0]);
    begin_at(&mut s, None, true, t);
    let mut s = change(s);
    tick_at(&mut s, true, t + HOLD_MS);
    assert!(s.holding.is_none() && !acted(&s));
}

/// A hold that signed nothing says so on the review itself.
fn said_on_the_review(case: &Case) {
    let mut s = up(case);
    if !on_show(&s).is_some_and(|w| w.review()) {
        return;
    }
    let before = draw(&s, 720, USUAL);
    s.unsigned = Some(Why::LetGo);
    assert!(draw(&s, 720, USUAL).px != before.px, "{}: nothing said", case.name);
}

pub fn every_review_is_held() {
    stopped_under(crate::side_states::no_route);
    stopped_under(crate::side_states::split);
    stopped_under(|mut s| {
        s.locked = true;
        s
    });

    for case in &cases() {
        holds(case);
        said_on_the_review(case);
    }
    chain::pick(false);
}
