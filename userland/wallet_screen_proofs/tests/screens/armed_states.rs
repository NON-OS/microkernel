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

//! The reviews of review_call.rs, armed, as the goldens and pins.rs
//! draw them: staking, the shield service, a publisher's bond, the consent
//! of a purchase and a swap that has a price.

use nonos_settle_proto::{Quote, KINDS};
use wallet_screen_proofs::wallet::act::Purpose;
use wallet_screen_proofs::wallet::arm::look::Arm;
use wallet_screen_proofs::wallet::arm::moves::Shown;
use wallet_screen_proofs::wallet::arm::on_show::on_show;
use wallet_screen_proofs::wallet::intent::{IntentStep, Publisher, PublisherSend};
use wallet_screen_proofs::wallet::order::fees::Fees;
use wallet_screen_proofs::wallet::order::guard::poll::now;
use wallet_screen_proofs::wallet::order::terms::arming::{Guard, ARM_MS};
use wallet_screen_proofs::wallet::publish::sending::Sending;
use wallet_screen_proofs::wallet::shield::probe::Shield;
use wallet_screen_proofs::wallet::state::shield_ui::{
    self as ui, SHIELD_DEPOSIT, SHIELD_REVIEW, SHIELD_SEND, SHIELD_WITHDRAW,
};
use wallet_screen_proofs::wallet::state::{
    State, VIEW_EXPORT, VIEW_NOX, VIEW_PUBLISHER, VIEW_PURCHASE, VIEW_SHIELD, VIEW_SWAP,
};

use crate::send_states::half;
use crate::side_states::{private_home, public_home};

const NOX: u128 = 1_000_000_000_000_000_000;

fn guard() -> Guard {
    Guard { drawn: true, since: Some(now().saturating_sub(ARM_MS)) }
}

/// `s` with its screen drawn and in focus for as long as arming takes.
pub fn armed(mut s: State) -> State {
    s.arm = Arm { shown: on_show(&s), guard: guard() };
    s
}

fn stake(purpose: Purpose, amount: u128) -> State {
    let mut s = public_home();
    s.view = VIEW_NOX;
    s.stake.position = 2;
    let mut d = crate::send_states::review().send.draft.expect("a draft");
    (d.purpose, d.asset, d.amount, d.value) = (purpose, 1, amount, 0);
    (d.to, d.recipient, d.gas) = ([0x57; 20], [0x57; 20], 182_000);
    s.stake.draft = Some(d);
    armed(s)
}

pub fn staking() -> State {
    stake(Purpose::Stake, 1_500 * NOX)
}

pub fn staking_held() -> State {
    half(staking(), Shown::StakeReview)
}

/// The private key asked for, on a screen of the older frame.
pub fn export_held() -> State {
    let mut s = public_home();
    s.view = VIEW_EXPORT;
    half(armed(s), Shown::Export)
}

pub fn allowing() -> State {
    stake(Purpose::Approve, 1_500 * NOX)
}

pub fn unstaking() -> State {
    stake(Purpose::Unstake, 0)
}

/// A review of the shield service; it runs on Sepolia alone, which the
/// drawing picks.
fn service(from: u8) -> State {
    let mut s = private_home();
    s.view = VIEW_SHIELD;
    s.shield = Shield::Present;
    let u = &mut s.shield_ui;
    (u.opened, u.screen, u.from, u.asset) = (true, SHIELD_REVIEW, from, 0);
    s
}

pub fn service_deposit() -> State {
    let mut s = service(SHIELD_DEPOSIT);
    s.shield_ui.review = Some(ui::Review {
        id: "7".into(),
        approval: false,
        amount: "0.1".into(),
        pool_fee: "0.0005".into(),
        shielded: "0.0995".into(),
        max_network_fee: "0.0021".into(),
        valid_for: "300".into(),
    });
    armed(s)
}

pub fn service_send() -> State {
    let mut s = service(SHIELD_SEND);
    s.shield_ui.to = crate::private_states::nox1();
    s.shield_ui.amount = "0.25".into();
    s.shield_ui.quote = Some(quote());
    armed(s)
}

pub fn service_withdraw() -> State {
    let mut s = service(SHIELD_WITHDRAW);
    s.shield_ui.payee.to_deposit = Some([0x61; 20]);
    s.shield_ui.payee.withdraw_to = Some(format!("0x{}", "61".repeat(20)));
    s.shield_ui.amount = "0.25".into();
    s.shield_ui.quote = Some(quote());
    armed(s)
}

fn quote() -> ui::Quote {
    ui::Quote {
        network_fee: "0.002".into(),
        protocol_fee: "0.0005".into(),
        total_fee: "0.0025".into(),
    }
}

/// 5,000 NOX bonded under a publisher's key.
pub fn bond() -> State {
    let mut s = public_home();
    s.view = VIEW_PUBLISHER;
    let kind = KINDS.iter().find(|k| k.id == 2).expect("the bond");
    let mut calldata = kind.calls[0].1.to_be_bytes().to_vec();
    calldata.extend([0x22; 32]);
    calldata.extend([0; 16]);
    calldata.extend((5_000 * NOX).to_be_bytes());
    let send = PublisherSend { kind: 2, chain_id: 1, from: s.acct.address, calldata };
    let quote = Quote {
        kind: 2,
        to: [0xB0; 20],
        nonce: 4,
        gas_limit: 160_000,
        max_fee: 2_000_000_000,
        max_priority: 100_000_000,
    };
    let call = Publisher::Bond { publisher_key: [0x22; 32], amount: 5_000 * NOX };
    let step = IntentStep::Review { quote };
    s.publisher.sending = Some(Sending::new(call, send, step, Vec::new()));
    armed(s)
}

/// The same once sent, the node having answered with another hash.
pub fn bond_sent() -> State {
    let mut s = bond();
    let sending = s.publisher.sending.as_mut().expect("a bond");
    sending.step = IntentStep::Sent([0xAB; 32]);
    sending.echo = Some([0xCD; 32]);
    s
}

/// The consent of a purchase whose fee the Shield quoted.
pub fn consent() -> State {
    let mut s = public_home();
    s.view = VIEW_PURCHASE;
    let mut p = crate::purchase::consent();
    p.fees = Fees::Quoted("0.04".into());
    (p.guard, p.armed) = (guard(), true);
    s.meter.purchase = Some(p);
    s
}

/// 12 USDC for NOX, the pool's price read, the router allowed.
pub fn swap() -> State {
    let mut s = public_home();
    s.view = VIEW_SWAP;
    (s.swap.from, s.swap.to, s.swap.step) = (2, 0, 1);
    (s.swap.amount_in, s.swap.digits) = (12, 2);
    let q = &mut s.swap.quote;
    (q.out_amount, q.impact_bps, q.gas, q.ready) = (340 * NOX, 12, 145_000, true);
    (s.reads.fee_ready, s.reads.fee_wei) = (true, 1_500_000_000);
    s
}

/// The rate is of whole units: 12 USDC for 340 NOX, and 0.5 of the same.
#[test]
fn the_rate_of_a_swap_is_of_one_whole_unit() {
    use wallet_screen_proofs::wallet::swap::rate_text;
    let read = |s: &State| {
        let mut b = [0u8; 64];
        let n = rate_text(s, &mut b);
        String::from_utf8(b[..n].to_vec()).unwrap()
    };
    let mut s = swap();
    assert_eq!(read(&s), "1 USDC = 28.3333 NOX");
    (s.swap.amount_in, s.swap.places, s.swap.point) = (5, 1, true);
    s.swap.quote.out_amount = 14 * NOX;
    assert_eq!(read(&s), "1 USDC = 28 NOX");
}
