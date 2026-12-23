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

//! Payouts an account refused: listed on Notes with what the pool keeps,
//! claimed through the review every call of the pool has, and never said to
//! be paid before the pool was asked.

use wallet_screen_proofs::wallet::act::Purpose;
use wallet_screen_proofs::wallet::chain;
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::screen::side::activity_payout::payout;
use wallet_screen_proofs::wallet::screen::side::review_private;
use wallet_screen_proofs::wallet::send::sent::{Act, Fate, Payee};
use wallet_screen_proofs::wallet::send::NO_ESTIMATE;
use wallet_screen_proofs::wallet::shield::pool_call::contract;
use wallet_screen_proofs::wallet::shield::pool_claim::{
    claim, in_words, not_read, planned, read_done, PAID, READING, REFUSED_AGAIN, REVERTED, TAKEN,
};
use wallet_screen_proofs::wallet::shield::pool_flow::landed;
use wallet_screen_proofs::wallet::shield::pool_owed::{owed_from, Payout};
use wallet_screen_proofs::wallet::shield::pool_plan::{CallHead, NO_PLAN};
use wallet_screen_proofs::wallet::state::shield_ui::{Kind, SHIELD_HOME, SHIELD_REVIEW};
use wallet_screen_proofs::wallet::state::State;

use crate::activity_states::sent;
use crate::notes_states::notes;
use crate::side_keys::{click, presses};

const OWN: [u8; 20] = [0x5a; 20];
/// A contract the wallet withdrew to.
const FOREIGN: [u8; 20] = [0x3c; 20];
const SPLIT: &str = "Two nodes gave different answers about the pool: one of them lies, or a \
                     block landed while reading. Nothing was read or made; try again in a minute.";

fn hex(b: &[u8; 20]) -> String {
    format!("0x{}", b.iter().map(|x| format!("{x:02x}")).collect::<String>())
}

/// The answer of the shield for `list`.
fn answer(list: &[([u8; 20], [u8; 20], u128)]) -> String {
    let line = |(to, asset, n): &([u8; 20], [u8; 20], u128)| {
        format!("owed={}|{}|{n}\n", hex(to), hex(asset))
    };
    format!("{}asked=5\nmore=0\n", list.iter().map(line).collect::<String>())
}

fn holds(list: &[([u8; 20], [u8; 20], u128)]) -> State {
    let mut s = notes();
    read_done(&mut s, &answer(list));
    s
}

/// 0.25 ETH of this account and an odd 12.5 NOX of a contract.
pub fn kept() -> State {
    holds(&[
        (OWN, [0; 20], 250_000_000_000_000_000),
        (FOREIGN, contract(1), 12_500_000_001_000_000_000),
    ])
}

/// Two hosts gave different answers.
pub fn unread() -> State {
    let mut s = notes();
    not_read(&mut s, SPLIT);
    s
}

/// The claim of the NOX, under review.
pub fn review() -> State {
    let mut s = crate::private_states::review();
    (s.shield_ui.screen, s.shield_ui.from) = (SHIELD_REVIEW, SHIELD_HOME);
    let flow = &mut s.shield_ui.flow;
    (flow.kind, flow.asset, flow.receiver) = (Kind::Claim, contract(1), FOREIGN);
    flow.base = 12_500_000_001_000_000_000;
    flow.calls[0].len = 68;
    let d = flow.draft.as_mut().expect("a call under review");
    (d.asset, d.amount) = (1, 0);
    s
}

/// A withdrawal whose account took it, one it did not, and one not read.
pub fn activity() -> State {
    let mut s = crate::activity_states::empty();
    s.side = wallet_screen_proofs::wallet::state::side::Side::Private;
    let eth = (0, 250_000_000_000_000_000);
    let done = Fate::Confirmed { ok: true };
    s.broadcast.sent.list.push(sent(1, 4_000, Act::Withdraw, eth, done));
    let mut other = sent(2, 2_000, Act::Withdraw, eth, done);
    other.did.to = Payee::Account([0x71; 20]);
    s.broadcast.sent.list.push(other);
    let claimed = sent(3, 60, Act::Claim, eth, Fate::InBlock { block: 26_628_540, ok: true });
    s.broadcast.sent.list.push(claimed);
    read_done(&mut s, &answer(&[(FOREIGN, [0; 20], eth.1)]));
    s
}

fn claims(s: &State) -> Vec<Press> {
    presses(s).into_iter().filter(|p| matches!(p, Press::Claim(_))).collect()
}

/// The state after a withdrawal to `to` landed, its payout not read yet.
fn withdrawn(to: [u8; 20]) -> State {
    let mut s = notes();
    let flow = &mut s.shield_ui.flow;
    (flow.kind, flow.receiver) = (Kind::Withdraw, to);
    flow.calls = vec![CallHead { to: [0x70; 20], wei: 0, len: 4 }];
    landed(&mut s, true);
    assert_eq!(s.shield_ui.news.as_deref(), Some(READING), "not said to be paid yet");
    s
}

fn news(s: &State) -> &str {
    s.shield_ui.news.as_deref().unwrap_or("")
}

pub fn claim_rules() {
    nothing_owed();
    owed_to_each();
    hosts_that_disagree();
    refused_again();
    answers();
}

fn nothing_owed() {
    let mut s = withdrawn(FOREIGN);
    read_done(&mut s, &answer(&[]));
    assert_eq!(news(&s), TAKEN);
    assert!(claims(&s).is_empty() && s.shield_ui.owed.settled.is_none());
    let row = sent(1, 0, Act::Withdraw, (0, 5), Fate::Confirmed { ok: true });
    assert_eq!(payout(&s, &row), None, "the row says Confirmed");
    claim(&mut s, 0);
    assert!(s.shield_ui.flow.calls.is_empty() && s.shield_ui.screen == SHIELD_HOME);
}

fn owed_to_each() {
    for to in [OWN, FOREIGN] {
        let mut s = withdrawn(to);
        read_done(&mut s, &answer(&[(to, [0; 20], 7)]));
        assert!(news(&s).contains("0.000000000000000007 ETH"), "{}", news(&s));
        assert_eq!(claims(&s), [Press::Claim(0)]);
        let mut row = sent(1, 0, Act::Withdraw, (0, 5), Fate::Confirmed { ok: true });
        row.did.to = Payee::Account(to);
        let (end, more) = payout(&s, &row).expect("not finished");
        assert!(end.contains("refused") && more.is_some_and(|m| m.contains("0007 ETH")));
        row.fate = Fate::InBlock { block: 9, ok: true };
        assert!(payout(&s, &row).is_some(), "said from its block on");
        for fate in [Fate::Confirmed { ok: false }, Fate::Waiting, Fate::Dropped] {
            row.fate = fate;
            assert_eq!(payout(&s, &row), None, "it paid nothing");
        }
        chain::pick(true);
        row.fate = Fate::Confirmed { ok: true };
        assert_eq!(payout(&s, &row), None, "no pool on this network");
        chain::pick(false);
        /* No shield answers here: the press leaves Notes up and says so. */
        click(&mut s, Press::Claim(0));
        assert!(s.shield_ui.failure.is_some() && s.shield_ui.screen == SHIELD_HOME);
    }
    assert_eq!(claims(&kept()), [Press::Claim(0), Press::Claim(1)]);
    let mut busy = kept();
    busy.shield_ui.flow.calls = vec![CallHead { to: [0; 20], wei: 0, len: 4 }];
    assert!(claims(&busy).is_empty(), "one call at a time");
    let odd = holds(&[(OWN, [0x99; 20], 5), (OWN, [0; 20], 6)]);
    assert_eq!(claims(&odd), [Press::Claim(1)], "a coin with no name is not offered");
}

fn hosts_that_disagree() {
    let mut s = withdrawn(FOREIGN);
    not_read(&mut s, SPLIT);
    assert!(news(&s).contains("could not be read"), "{}", news(&s));
    assert!(claims(&s).is_empty() && s.shield_ui.owed.read.is_none());
    let row = sent(1, 0, Act::Withdraw, (0, 5), Fate::Confirmed { ok: true });
    let (end, _) = payout(&s, &row).expect("not finished");
    assert!(end.contains("not checked"));
    let mut known = kept();
    not_read(&mut known, SPLIT);
    assert!(claims(&known).is_empty(), "nothing is offered on an older reading");
}

fn refused_again() {
    let mut s = review();
    assert_eq!(in_words(&s, Purpose::Shield, NO_ESTIMATE), REFUSED_AGAIN);
    assert_eq!(in_words(&s, Purpose::Shield, NO_PLAN), NO_PLAN);
    assert_eq!(in_words(&notes(), Purpose::Shield, NO_ESTIMATE), NO_ESTIMATE);
    landed(&mut s, false);
    assert_eq!((news(&s), s.shield_ui.screen), (REVERTED, SHIELD_HOME));
    assert!(s.shield_ui.flow.calls.is_empty() && s.shield_ui.flow.draft.is_none());
    read_done(&mut s, &answer(&[(FOREIGN, contract(1), 9)]));
    assert_eq!(news(&s), REVERTED, "still said");
    assert_eq!(claims(&s), [Press::Claim(0)], "and it can be claimed again");
    let mut s = review();
    landed(&mut s, true);
    assert_eq!(news(&s), PAID);
    let s = review();
    let d = s.shield_ui.flow.draft.as_ref().expect("a call under review");
    let (pinned, rows) = review_private::review_all(&s, d);
    assert_eq!(pinned.amount, "12.500000001 NOX");
    assert!(pinned.to.eq_ignore_ascii_case(&hex(&FOREIGN)));
    assert!(pinned.most.ends_with("ETH, all of it fee"), "{}", pinned.most);
    assert!(rows.iter().any(|r| r.name == "Who can claim" && r.value.starts_with("anyone")));
}

/// An answer is taken whole or not at all, and a call only if it is a claim.
fn answers() {
    let good = answer(&[(OWN, [0; 20], 7)]);
    assert_eq!(owed_from(&good).expect("a list").list.len(), 1);
    let own = hex(&OWN);
    for bad in [
        String::new(),
        String::from("owed=\nasked=1\nmore=0\n"),
        good.replace("|7", "|0"),
        good.replace("|7", "|7|1"),
        good.replace("|7", ""),
        good.replace("asked=5", "asked=0"),
        good.replace("more=0\n", ""),
        good.replace(&own, "0x5a"),
    ] {
        assert!(owed_from(&bad).is_err(), "{bad}");
        let mut s = notes();
        read_done(&mut s, &bad);
        assert!(s.shield_ui.owed.read.is_none() && s.shield_ui.owed.failed.is_some());
    }
    let short = owed_from(&good.replace("more=0", "more=3")).expect("a list");
    let mut s = notes();
    s.shield_ui.owed.read = Some(short);
    assert_eq!(s.shield_ui.owed.payout(&FOREIGN, &[0; 20]), Payout::Unread, "it may be cut off");

    let pool = chain::current().pool.as_ref().expect("a pool").address;
    let call = |to: &[u8; 20], wei: u8, len: usize| format!("call={}|{wei}|{len}\n", hex(to));
    let one = format!("amount=7\n{}", call(&pool, 0, 68));
    for bad in [
        one.replace("amount=7", "amount=0"),
        call(&pool, 0, 68),
        format!("amount=7\n{}", call(&OWN, 0, 68)),
        format!("amount=7\n{}", call(&pool, 1, 68)),
        format!("amount=7\n{}", call(&pool, 0, 100)),
        format!("{one}{}", call(&pool, 0, 68)),
    ] {
        let mut s = review();
        (s.shield_ui.flow.draft, s.shield_ui.flow.base) = (None, 0);
        planned(&mut s, &bad);
        assert_eq!(s.shield_ui.failure.as_deref(), Some(NO_PLAN), "{bad}");
        assert!(s.shield_ui.flow.calls.is_empty() && s.shield_ui.screen == SHIELD_HOME);
    }
    /* A claim nobody here asked for. */
    let mut s = notes();
    planned(&mut s, &one);
    assert!(s.shield_ui.flow.calls.is_empty());
    assert_eq!(s.shield_ui.failure.as_deref(), Some(NO_PLAN), "refused, not begun");
}
