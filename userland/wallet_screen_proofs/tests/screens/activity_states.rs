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

use wallet_screen_proofs::wallet::chain;
use wallet_screen_proofs::wallet::send::sent::{Act, Did, Fate, Payee, Sent};
use wallet_screen_proofs::wallet::state::shield_ui::Kind;
use wallet_screen_proofs::wallet::state::side::Side;
use wallet_screen_proofs::wallet::state::{State, VIEW_ACTIVITY};

use crate::side_keys::{column, presses};
use crate::side_states::{opened, routed};

/// The fixed clock of the screen proofs' libc, less `s` seconds.
const NOW_MS: i64 = 8_049_000;

pub fn sent(n: u8, ago_s: i64, act: Act, sum: (u8, u128), fate: Fate) -> Sent {
    let (fee_cap, token) = (12_345_678_901_234_567, (sum.0 != 0).then_some(sum));
    let to = match act {
        Act::PayPrivately => Payee::Private(*b"nox1bgfdm", *b"ui4crrow"),
        _ => Payee::Account([0x3c; 20]),
    };
    Sent {
        chain: chain::current().id,
        from: [0x5a; 20],
        nonce: u64::from(n),
        hash: [n.wrapping_mul(37).wrapping_add(11); 32],
        at_ms: NOW_MS - ago_s * 1000,
        eth_cost: fee_cap,
        token,
        did: Did { act, asset: sum.0, amount: sum.1, to, fee_cap },
        fate,
        misses: 0,
        unknown: false,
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

/// One reverted and one dropped, on the Private side.
pub fn failed() -> State {
    let mut s = empty();
    s.side = Side::Private;
    let usdc = (2, 25_500_000);
    s.broadcast.sent.list.push(sent(4, 900, Act::Withdraw, usdc, Fate::Confirmed { ok: false }));
    s.broadcast.sent.list.push(sent(5, 120, Act::PayPrivately, ODD, Fate::Dropped));
    s
}

/// Activity has nothing to press beyond the column.
pub fn activity_presses() {
    assert_eq!(presses(&filled()), column(Side::Ethereum));
    assert_eq!(presses(&failed()), column(Side::Private));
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
        (Kind::Insert, Act::Insert, Payee::Account(d.recipient), d.amount),
    ] {
        s.shield_ui.flow.kind = kind;
        let got = did(&s, &d);
        assert_eq!(got, Did { act, asset: d.asset, amount, to, fee_cap: d.fee_cap_wei() });
    }
}
