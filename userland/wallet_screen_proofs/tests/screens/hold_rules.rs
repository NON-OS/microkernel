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

//! Signing only by holding (send/hold.rs): a hold signs once HOLD_MS have
//! passed over the same transaction with focus kept; letting go, losing
//! focus or any change to what would be signed ends it with nothing signed.

use wallet_screen_proofs::wallet::act::Purpose;
use wallet_screen_proofs::wallet::send::hold::{of, Hold, Step, HOLD_MS};
use wallet_screen_proofs::wallet::send::Draft;

fn draft() -> Draft {
    Draft {
        purpose: Purpose::Pay,
        asset: 0,
        recipient: [0x8c; 20],
        amount: 3,
        to: [0x8c; 20],
        value: 3,
        data: Vec::new(),
        gas: 21_000,
        nonce: 7,
        tip: 1,
        max_fee: 30,
        chain_id: 1,
        from: Default::default(),
    }
}

#[test]
fn a_hold_signs_only_once_held_long_enough() {
    let d = of(&draft());
    let h = Hold::default().press(1_000, d);
    assert!(h.holding());
    assert_eq!(h.step(1_000 + HOLD_MS / 2, d, true).1, Step::Held(500));
    assert_eq!(h.step(1_000 + HOLD_MS - 1, d, true).1, Step::Held(999));
    let (after, step) = h.step(1_000 + HOLD_MS, d, true);
    assert_eq!(step, Step::Sign);
    assert!(!after.holding(), "one hold signs once");
    assert_eq!(after.step(9_999, d, true).1, Step::Idle);
    assert_eq!(h.press(1_400, d), h, "a repeated press keeps the hold it had");
}

#[test]
fn letting_go_losing_focus_or_a_change_signs_nothing() {
    let d = of(&draft());
    let h = Hold::default().press(1_000, d);
    assert!(!h.release().holding());
    assert_eq!(h.release().step(1_000 + HOLD_MS, d, true).1, Step::Idle);
    let (lost, step) = h.step(1_000 + HOLD_MS, d, false);
    assert_eq!((lost.holding(), step), (false, Step::Idle), "focus lost");
    let changes: [fn(&mut Draft); 9] = [
        |x| x.recipient[0] ^= 1,
        |x| x.amount += 1,
        |x| x.to[19] ^= 1,
        |x| x.value += 1,
        |x| x.gas += 1,
        |x| x.nonce += 1,
        |x| x.max_fee += 1,
        |x| x.chain_id = 11_155_111,
        |x| x.data.push(0),
    ];
    for change in changes {
        let mut other = draft();
        change(&mut other);
        let (ended, step) = h.step(1_000 + HOLD_MS, of(&other), true);
        assert_eq!((ended.holding(), step), (false, Step::Idle), "a changed field");
        assert_ne!(h.press(1_200, of(&other)), h, "a press over another starts afresh");
    }
}

/// The rule the button, the press and each tick ask: a review on show with
/// a route and no split may be signed, and nothing else.
#[test]
fn a_stopped_review_starts_no_hold_and_ends_one_under_way() {
    use crate::side_states::{no_route, split};
    use wallet_screen_proofs::wallet::event::hold_sign::stopped;
    assert!(!stopped(&crate::send_states::review()));
    assert!(stopped(&no_route(crate::send_states::review())), "no route");
    assert!(stopped(&split(crate::send_states::review())), "two nodes disagree");
    let src = include_str!("../../../capsule_wallet_nonos/src/wallet/event/hold_sign.rs");
    let start = src.find("pub fn start(").unwrap();
    let press = src.find("state.hold = state.hold.press(").unwrap();
    assert!(src[start..press].contains("if stopped(state) {"), "the press asks it");
    assert!(src.contains("focused() && shown.is_some() && !stopped(state)"), "each tick asks it");
}
