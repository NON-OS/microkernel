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

//! Activity, as the ledger of sent transactions fills it: nothing sent yet,
//! a payment confirmed, a token payment waiting and a listing signed, and
//! one that reverted beside one that was dropped.

use wallet_screen_proofs::wallet::accounts::Account;
use wallet_screen_proofs::wallet::chain;
use wallet_screen_proofs::wallet::history::book::Amiss;
use wallet_screen_proofs::wallet::history::file::Span;
use wallet_screen_proofs::wallet::history::{reading, Kept, Seen, Way};
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::screen::side::activity_rows::what;
use wallet_screen_proofs::wallet::screen::side::{activity, activity_shield};
use wallet_screen_proofs::wallet::send::sent::{Act, Did, Fate, Payee, Sent, Word};
use wallet_screen_proofs::wallet::shield::reply::entries;
use wallet_screen_proofs::wallet::state::shield_ui::Kind;
use wallet_screen_proofs::wallet::state::side::Side;
use wallet_screen_proofs::wallet::state::{State, VIEW_ACTIVITY};

use crate::private_states::SETTLE_ACCOUNT;
use crate::side_keys::{column, presses};
use crate::side_states::{opened, routed};

/// The fixed clock of the screen proofs' libc, less `s` seconds.
const NOW_MS: i64 = 8_049_000;
/// Its day, in unix seconds.
const NOW_S: u64 = 1_792_836_000;

pub fn sent(n: u8, ago_s: i64, act: Act, sum: (u8, u128), fate: Fate) -> Sent {
    let (fee_cap, token) = (12_345_678_901_234_567, (sum.0 != 0).then_some(sum));
    let to = match act {
        Act::PayPrivately => Payee::Private(*b"nox1bgfdm", *b"ui4crrow"),
        _ => Payee::Account([0x3c; 20]),
    };
    Sent {
        chain: chain::current().id,
        from: [0x5a; 20],
        signer: None,
        nonce: u64::from(n),
        hash: [n.wrapping_mul(37).wrapping_add(11); 32],
        at_ms: NOW_MS - ago_s * 1000,
        at_s: None,
        eth_cost: fee_cap,
        token,
        did: Did { act, asset: sum.0, amount: sum.1, to, fee_cap },
        fate,
        misses: 0,
        word: Word::Taken,
    }
}

/// 0.003000000000000001 ETH: a figure that rounding would lose.
const ODD: (u8, u128) = (0, 3_000_000_000_000_001);

pub fn empty() -> State {
    let mut s = routed(opened(VIEW_ACTIVITY));
    s.side = Side::Ethereum;
    s
}

/// A payment confirmed, 150 NOX staked and waiting for a block, a listing signed.
pub fn filled() -> State {
    let mut s = empty();
    let nox = (1, 150_000_000_000_000_000_000);
    let ledger = &mut s.broadcast.sent;
    ledger.list.push(sent(1, 3_600 * 3, Act::Pay, ODD, Fate::Confirmed { ok: true }));
    ledger.list.push(sent(2, 40, Act::Stake, nox, Fate::Waiting));
    let listing = sent(3, 600, Act::Publish, (0, 0), Fate::InBlock { block: 26_628_540, ok: true });
    ledger.publisher.push(listing.hash);
    ledger.list.push(listing);
    /* Another account's, not this one's: not listed. */
    let mut other = sent(6, 20, Act::Pay, ODD, Fate::Waiting);
    other.from = [0x11; 20];
    ledger.list.push(other);
    s
}

/// More than one window holds.
pub fn many() -> State {
    let mut s = empty();
    for n in 1..=30 {
        s.broadcast.sent.list.push(sent(
            n,
            i64::from(n),
            Act::Pay,
            ODD,
            Fate::Confirmed { ok: true },
        ));
    }
    s
}

/// One reverted, one dropped, one the node refused and one it never answered
/// for, on the Private side.
pub fn failed() -> State {
    let mut s = empty();
    s.side = Side::Private;
    s.acct.settle = Some(Account { index: 1, id: 9, address: SETTLE_ACCOUNT, branched: false });
    let usdc = (2, 25_500_000);
    let settle = |s| Sent { from: SETTLE_ACCOUNT, ..s };
    let withdrawn = sent(4, 900, Act::Withdraw, usdc, Fate::Confirmed { ok: false });
    s.broadcast.sent.list.push(settle(withdrawn));
    s.broadcast.sent.list.push(settle(sent(5, 120, Act::PayPrivately, ODD, Fate::Dropped)));
    s.broadcast.sent.list.push(sent(9, 60, Act::Deposit, ODD, Fate::NotSent));
    let mut cut = sent(10, 30, Act::Deposit, usdc, Fate::Waiting);
    cut.word = Word::Unknown;
    s.broadcast.sent.list.push(cut);
    s
}

/// Received in public, by a private payment and in tokens, beside what was
/// sent on an earlier day; older rows dropped.
pub fn received() -> State {
    let mut s = filled();
    (s.vault.saved, s.history.kept, s.history.dropped) = (true, Kept::Disk, 12);
    let day = |ago: u64| NOW_S - ago;
    let row = |way, asset, amount, block, ago, hash| Seen {
        chain: chain::current().id,
        me: [0x5a; 20],
        way,
        asset,
        amount,
        block,
        at_s: day(ago),
        hash: [hash; 32],
    };
    s.history.seen = Vec::from([
        row(Way::PoolPrivate(12), 0, ODD.1, 26_628_101, 5_340, 0),
        row(Way::PoolPublic(4), 1, 40_000_000_000_000_000_000, 26_600_004, 342_000, 0),
        row(Way::TokenIn([0x3c; 20]), 2, 25_500_000, 26_500_000, 1_542_540, 0x4d),
        row(Way::TokenOut([0x21; 20]), 2, 9_000_000, 26_400_000, 2_742_540, 0x5e),
    ]);
    let (chain, me) = (chain::current().id, [0x5a; 20]);
    s.history.spans = vec![Span { chain, me, low: 25_628_533, high: 26_628_533 }];
    let mut old = sent(8, 0, Act::Pay, ODD, Fate::Confirmed { ok: true });
    old.at_s = Some(day(200_000));
    s.broadcast.sent.list.push(old);
    s
}

/// The buttons of Activity: reading from the chain, and forgetting.
fn both() -> Vec<Press> {
    vec![Press::Footer(1), Press::Footer(0)]
}

/// The history on the disk is an older copy, and Forget was pressed once.
pub fn older() -> State {
    let mut s = filled();
    (s.vault.saved, s.history.amiss) = (true, Some(Amiss::Older));
    crate::side_keys::click(&mut s, Press::Footer(0));
    s
}

/// Forget the history is the one press; it asks once more, says so, and
/// then every settled row is gone and the one on its way stays.
pub fn activity_presses() {
    let read = vec![Press::Footer(1)];
    assert_eq!(presses(&empty()), [column(Side::Ethereum), read].concat(), "nothing to forget");
    assert_eq!(presses(&failed()), [column(Side::Private), both()].concat());
    let mut s = received();
    s.vault.saved = false;
    assert_eq!(presses(&s), [column(Side::Ethereum), both()].concat());
    assert_eq!(activity::listed(&s).len(), 8);
    crate::side_keys::click(&mut s, Press::Footer(1));
    assert!(reading::on(&s), "a reading starts");
    crate::side_keys::click(&mut s, Press::Footer(1));
    assert!(!reading::on(&s), "and stops");
    crate::side_keys::click(&mut s, Press::Footer(0));
    assert_eq!(activity::listed(&s).len(), 8, "the first press only asks");
    assert!(s.failure.is_some());
    /* Then Keep it stands beside it, and the notice says so too. */
    assert!(!presses(&s).contains(&Press::Footer(1)));
    crate::side_keys::click(&mut s, Press::Dismiss);
    assert!(s.failure.is_none() && !s.history.asked && activity::listed(&s).len() == 8);
    crate::side_keys::click(&mut s, Press::Footer(0));
    crate::side_keys::click(&mut s, Press::Footer(0));
    assert_eq!(s.failure, None);
    let left = activity::listed(&s).len();
    assert_eq!((left, s.history.seen.len(), s.history.dropped), (2, 0, 0));
    assert!(s.broadcast.sent.list.iter().all(|x| x.fate.open()));
}

/// What the Private side's own account sent is on that side alone, under its
/// name, and a send of an account this wallet does not know is on neither.
#[test]
fn a_settle_is_listed_on_the_private_side_alone() {
    use wallet_screen_proofs::wallet::screen::side::activity::listed;
    let mut s = failed();
    assert_eq!(listed(&s).len(), 4);
    s.side = Side::Ethereum;
    assert_eq!(listed(&s).len(), 2, "the deposits of the open account");
    s.side = Side::Private;
    s.acct.settle = None;
    assert_eq!(listed(&s).len(), 2, "not named before it is known to be its");
}

/// Rows of another network, and what another account received, are kept and
/// not listed here.
#[test]
fn rows_of_another_network_or_account_are_not_listed() {
    use wallet_screen_proofs::wallet::screen::side::activity::listed;
    let mut s = received();
    let all = listed(&s).len();
    let elsewhere = chain::current().id + 1;
    let paid = sent(21, 5, Act::Pay, ODD, Fate::Waiting);
    s.broadcast.sent.list.push(Sent { chain: elsewhere, ..paid });
    let got = s.history.seen[2];
    s.history.seen.push(Seen { chain: elsewhere, ..got });
    s.history.seen.push(Seen { me: [0x11; 20], ..got });
    assert_eq!(listed(&s).len(), all);
}

/// What is signed for the pool is recorded as the person asked it: the call
/// itself carries no amount and names only the pool contract.
pub fn recorded() {
    use wallet_screen_proofs::wallet::send::did;
    let mut s = crate::private_states::review();
    let d = s.shield_ui.flow.draft.clone().expect("a draft under review");
    let flow = &mut s.shield_ui.flow;
    (flow.base, flow.receiver) = (ODD.1, [7; 20]);
    flow.to = format!("nox1bgfdm{}ui4crrow", "q".repeat(1_992));
    for (kind, act, to, amount) in [
        (Kind::Send, Act::PayPrivately, Payee::Private(*b"nox1bgfdm", *b"ui4crrow"), ODD.1),
        (Kind::Withdraw, Act::Withdraw, Payee::Account([7; 20]), ODD.1),
        (Kind::Claim, Act::Claim, Payee::Account([7; 20]), ODD.1),
        (Kind::Insert, Act::Insert, Payee::Account(d.recipient), d.amount),
    ] {
        s.shield_ui.flow.kind = kind;
        let got = did(&s, &d);
        assert_eq!(got, Did { act, asset: d.asset, amount, to, fee_cap: d.fee_cap_wei() });
    }
}

/// On the Shield's own network: a private payment and a withdrawal the
/// service handed on, a receipt, and a deposit listed once as the wallet's.
pub fn through_the_shield() -> State {
    chain::pick(true);
    let mut s = empty();
    let mut mine = sent(9, 30, Act::Deposit, (1, 5_000_000_000_000_000_000), Fate::Waiting);
    mine.hash = [0xd1; 32];
    s.broadcast.sent.list.push(mine);
    let body = format!(
        "history=1\nhistory_cut=2\n\
         entry=received|NOX|40|done||{}\n\
         entry=deposit|NOX|5|on its way|0x{}|{}\n\
         entry=sent|ETH|0.25|on its way||{}\n\
         entry=withdrawn|ETH|0.1|done|0x{}|{}\n",
        NOW_S - 7_200,
        "D1".repeat(32),
        NOW_S - 30,
        NOW_S - 90,
        "e2".repeat(32),
        NOW_S - 3_000
    );
    s.shield_ui.history = entries(&body).expect("a history");
    (s.shield_ui.history_cut, s.shield_ui.opened) = (2, true);
    chain::pick(false);
    s
}

/// The service's rows stand among the wallet's, none of them twice.
pub fn shield_rows() {
    let mut s = through_the_shield();
    chain::pick(true);
    let heads = |s: &State| -> Vec<String> {
        let row = |r: &activity::Row| match r {
            activity::Row::Sent(s) => what(&s.did),
            activity::Row::Shield(e) => activity_shield::lines(e, NOW_S).0.concat_words(),
            activity::Row::Seen(_) => String::from("read"),
        };
        activity::listed(s).iter().map(row).collect()
    };
    assert_eq!(
        heads(&s),
        [
            "Deposit of 5 NOX",
            "Private payment of 0.25 ETH, Not seen in the pool yet, Through the Shield, 1 min ago",
            "Withdrawal of 0.1 ETH, Settled in the pool, Through the Shield, 50 min ago",
            "Private payment received, 40 NOX, Settled in the pool, Through the Shield, 2 h ago",
        ]
    );
    /* A deposit without its id yet is the unsettled row of the wallet. */
    s.shield_ui.history[1].tx = None;
    assert_eq!(heads(&s).len(), 5, "that row went, so this is another");
    s.broadcast.sent.list[0].word = Word::Unknown;
    assert_eq!(heads(&s).len(), 4);
    /* A row of another network is not the one the service tells of. */
    s.broadcast.sent.list[0].chain += 1;
    assert_eq!(heads(&s).len(), 4, "the service's deposit stands for itself");
    s.broadcast.sent.list[0].chain -= 1;
    s.shield_ui.opened = false;
    assert_eq!(activity_shield::said(&s).len(), 3);
    chain::pick(false);
    assert!(heads(&s).is_empty() && activity_shield::said(&s).is_empty(), "not on mainnet");
}

trait Words {
    fn concat_words(&self) -> String;
}

impl Words for [(String, String); 2] {
    fn concat_words(&self) -> String {
        let [(a, b), (c, d)] = self;
        [a.as_str(), b, c, d].join(", ")
    }
}

/// One payment of ETH, just sent.
pub fn a_send() -> Sent {
    sent(1, 5, Act::Pay, ODD, Fate::Waiting)
}

#[test]
fn the_last_payment_screen_is_titled_by_what_became_of_it() {
    use wallet_screen_proofs::wallet::screen::pay::done_said::title;
    let mut s = empty();
    assert_eq!(title(&s), "Not sent", "the network did not take it");
    s.broadcast.ready = true;
    assert_eq!(title(&s), "Sent", "taken, nothing heard yet");
    for (fate, said) in [
        (Fate::Waiting, "Sent"),
        (Fate::Confirmed { ok: true }, "Sent"),
        (Fate::InBlock { block: 9, ok: false }, "Reverted"),
        (Fate::Confirmed { ok: false }, "Reverted"),
        (Fate::NotSent, "Not sent"),
        (Fate::Replaced, "Not paid"),
        (Fate::Dropped, "Not paid"),
    ] {
        let one = sent(3, 60, Act::Pay, (0, 1), fate);
        s.broadcast.hash = one.hash;
        s.broadcast.sent.list.clear();
        s.broadcast.sent.list.push(one);
        assert_eq!(title(&s), said, "{fate:?}");
    }
}
