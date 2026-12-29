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
use nonos_nox_config::SEPOLIA_SHIELD;
use nonos_settle_proto::Quote;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::ttf::text_scale::set_steps;
use nonos_toolkit::widgets::Rect;
use wallet_screen_proofs::wallet::arm::gate::refusal;
use wallet_screen_proofs::wallet::chain;
use wallet_screen_proofs::wallet::event::hold_sign::{begin_at, stopped};
use wallet_screen_proofs::wallet::event::on_event;
use wallet_screen_proofs::wallet::intent::IntentStep;
use wallet_screen_proofs::wallet::order::buy::Buy;
use wallet_screen_proofs::wallet::order::fees::Fees;
use wallet_screen_proofs::wallet::order::guard::poll::now;
use wallet_screen_proofs::wallet::order::read::Named;
use wallet_screen_proofs::wallet::paint::paint;
use wallet_screen_proofs::wallet::screen::hits::{self, Press};
use wallet_screen_proofs::wallet::screen::side::pinned::{all_seen, waits};
use wallet_screen_proofs::wallet::send::Draft;
use wallet_screen_proofs::wallet::state::shield_ui::SHIELD_SETTLE;
use wallet_screen_proofs::wallet::state::{State, VIEW_SHIELD};

use crate::shot::Shot;
use crate::sides::USUAL;

/// A window lower than the wallet asks for.
pub const LOW: u32 = 330;

type Change = fn(&mut State);

/// A review: its name, how its state is made, and what changes its amount, its
/// receiver and its cost alone.
pub struct Case {
    pub name: &'static str,
    pub make: fn() -> State,
    pub changes: [Change; 3],
}

pub fn draw(state: &State, h: u32, steps: u8) -> Shot {
    /* The shield service has its pool on Sepolia alone. */
    let service = state.view == VIEW_SHIELD && state.shield_ui.flow.draft.is_none();
    chain::pick(service);
    set_scale(4);
    set_steps(steps);
    let mut px = vec![0u32; (1280 * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: 1280, width: 1280, height: h };
    paint(state, &mut fb);
    set_steps(USUAL);
    chain::pick(false);
    Shot { w: 1280, h, px }
}

/// The button that signs: Buy stands after Close, the others first.
pub fn sign(name: &str) -> Press {
    Press::Footer(u8::from(name == "purchase"))
}

/// The rectangle that takes the press that signs, if any does.
pub fn signs(name: &str) -> Option<Rect> {
    (0..hits::count()).filter_map(hits::nth).find(|(p, _)| *p == sign(name)).map(|(_, r)| r)
}

pub fn wheel(state: &mut State, notches: i32) {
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

pub fn cases() -> Vec<Case> {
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
    let mut all = vec![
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
        Case {
            name: "claim",
            make: crate::claim_states::review,
            changes: [more, |s| s.shield_ui.flow.receiver[9] ^= 1, dearer],
        },
        Case { name: "insert", make: insert, changes: [|s| call(s).value += 1, contract, dearer] },
        Case { name: "approval", make: || crate::pool_forms::nox_call(0), changes: deposit },
        Case { name: "deposit", make: || crate::pool_forms::nox_call(1), changes: deposit },
    ];
    all.extend(armed());
    all.retain(|c| SEPOLIA_SHIELD || !c.name.starts_with("service"));
    all
}

fn stake(s: &mut State) -> &mut Draft {
    s.stake.draft.as_mut().expect("a stake under review")
}

fn quoted(s: &mut State) -> &mut Quote {
    match &mut s.publisher.sending.as_mut().expect("a bond").step {
        IntentStep::Review { quote } => quote,
        _ => panic!("not under review"),
    }
}

fn buying(s: &mut State) -> &mut Buy {
    match &mut s.meter.purchase.as_mut().expect("a purchase").read {
        Ok(Named::Escrow(b)) => b,
        _ => panic!("not an escrow"),
    }
}

/// The reviews of review_call.rs.
fn armed() -> Vec<Case> {
    use crate::armed_states as a;
    let staked: [Change; 3] =
        [|s| stake(s).amount += 1, |s| stake(s).to[9] ^= 1, |s| stake(s).max_fee += 1];
    let more: Change = |s| s.shield_ui.amount.push('1');
    let fee: Change = |s| s.shield_ui.quote.as_mut().unwrap().total_fee.push('1');
    vec![
        Case { name: "stake", make: a::staking, changes: staked },
        Case { name: "stake approval", make: a::allowing, changes: staked },
        Case {
            name: "unstake",
            make: a::unstaking,
            changes: [|s| s.stake.position = 3, staked[1], staked[2]],
        },
        Case {
            name: "service deposit",
            make: a::service_deposit,
            changes: [
                |s| s.shield_ui.review.as_mut().unwrap().amount.push('1'),
                |s| s.shield_ui.from = SHIELD_SETTLE,
                |s| s.shield_ui.review.as_mut().unwrap().max_network_fee.push('1'),
            ],
        },
        Case {
            name: "service payment",
            make: a::service_send,
            changes: [more, |s| s.shield_ui.to.replace_range(300..301, "q"), fee],
        },
        Case {
            name: "service withdrawal",
            make: a::service_withdraw,
            changes: [
                more,
                |s| s.shield_ui.payee.withdraw_to = Some(format!("0x{}", "62".repeat(20))),
                fee,
            ],
        },
        Case {
            name: "publisher bond",
            make: a::bond,
            changes: [
                |s| *s.publisher.sending.as_mut().unwrap().send.calldata.last_mut().unwrap() ^= 1,
                |s| quoted(s).to[9] ^= 1,
                |s| quoted(s).max_fee += 1,
            ],
        },
        Case {
            name: "purchase",
            make: a::consent,
            changes: [
                |s| buying(s).amount += 1,
                |s| buying(s).payee[9] ^= 1,
                |s| {
                    s.meter.purchase.as_mut().unwrap().fees = Fees::Quoted("0.05".into());
                },
            ],
        },
    ]
}

/// Whether `now` differs from `was` between the end of the content, as last
/// drawn, and the `button` that signs.
pub fn seen(was: &Shot, now: &Shot, button: Rect) -> bool {
    let rows = (hits::scroll_bounds().1 * 1280) as usize..(button.y * 1280) as usize;
    was.px[rows.clone()] != now.px[rows]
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
        let button = signs(name).unwrap_or_else(|| panic!("{name} at {steps} does not sign"));
        for (i, change) in case.changes.iter().enumerate() {
            let mut other = (case.make)();
            other.scroll = state.scroll;
            change(&mut other);
            let now = draw(&other, 720, steps);
            assert!(
                seen(&was, &now, button),
                "{name} at {steps}, scrolled {notches}: change {i} is out of sight"
            );
        }
    }
}

/// A window with no room for the three: nothing signs until they were seen.
fn waits_to_be_seen(case: &Case, steps: u8) {
    let (name, mut state) = (case.name, (case.make)());
    draw(&state, LOW, steps);
    if !waits() {
        return assert!(signs(name).is_some(), "{name} at {steps}");
    }
    assert!(signs(name).is_none() && stopped(&state), "{name} at {steps} signs unseen");
    begin_at(&mut state, Some(sign(name)), true, now());
    assert!(state.status.ends_with(b"were shown"), "{name} at {steps}: the press is held");
    /* A notch at a time until it signs, so no line is passed unseen; then
     * to the end, where it still signs. */
    for _ in 0..80 {
        wheel(&mut state, 1);
        draw(&state, LOW, steps);
        if !waits() {
            break;
        }
    }
    wheel(&mut state, 80);
    draw(&state, LOW, steps);
    assert!(!waits() && signs(name).is_some(), "{name} at {steps} never signs");
    (case.changes[1])(&mut state);
    draw(&state, LOW, steps);
    assert!(waits() && signs(name).is_none(), "{name} at {steps}: another receiver unseen");
}

pub fn pins_all() {
    assert!(all_seen(0b111, 3) && !all_seen(0b101, 3) && !all_seen(u32::MAX, 32));
    assert!(refusal(true, false).is_none(), "armed and seen, it signs");
    assert!(refusal(true, true).is_some() && refusal(false, false).is_some());
    for steps in 0..=7 {
        for case in cases() {
            stands(&case, steps);
            waits_to_be_seen(&case, steps);
        }
    }
    crate::attest_state::attest_pins();
    crate::hold_all::every_review_is_held();
    crate::hold_older::older_presses_are_held();
    crate::hold_older::older_presses_say_they_are_not_listed();
    unlisted();
    if SEPOLIA_SHIELD {
        crate::activity_states::shield_rows();
        crate::service_rows::the_service_sends_what_was_written_down();
    }
    crate::older_pool::where_it_is();
    crate::remove_states::remove_rules();
    crate::scan_states::scan_rules();
    let first = &cases()[0];
    draw(&(first.make)(), LOW, 7);
    assert!(waits(), "the largest words have no room in a low window");
    draw(&(first.make)(), 720, USUAL);
    assert!(!waits());
}

/// The second press is never the first a person hears of it: while the disk
/// takes no row, every review says so and can still be signed.
fn unlisted() {
    use wallet_screen_proofs::wallet::send::sent::{Act, Payee};
    for case in cases().iter().filter(|c| c.name != "purchase") {
        let was = draw(&(case.make)(), 720, USUAL);
        let mut s = (case.make)();
        s.history.told = Some((Act::Pay, 0, 1, Payee::Account([1; 20])));
        let now = draw(&s, 720, USUAL);
        assert!(signs(case.name).is_some(), "{}: signed all the same", case.name);
        assert!(was.px != now.px, "{}: not said", case.name);
    }
}
