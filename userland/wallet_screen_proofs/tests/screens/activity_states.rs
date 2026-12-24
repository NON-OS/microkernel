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
use wallet_screen_proofs::wallet::send::sent::{Fate, Sent};
use wallet_screen_proofs::wallet::state::side::Side;
use wallet_screen_proofs::wallet::state::{State, VIEW_ACTIVITY};

use crate::side_keys::{column, presses};
use crate::side_states::{opened, routed};

/// The fixed clock of the screen proofs' libc, less `s` seconds.
const NOW_MS: i64 = 8_049_000;

fn sent(n: u8, ago_s: i64, token: Option<(u8, u128)>, fate: Fate) -> Sent {
    Sent {
        chain: chain::current().id,
        from: [0x5a; 20],
        nonce: u64::from(n),
        hash: [n.wrapping_mul(37).wrapping_add(11); 32],
        at_ms: NOW_MS - ago_s * 1000,
        eth_cost: 2_310_000_000_000_000,
        token,
        fate,
        misses: 0,
        unknown: false,
    }
}

pub fn empty() -> State {
    let mut s = routed(opened(VIEW_ACTIVITY));
    s.side = Side::Ethereum;
    s
}

/// A payment confirmed, 150 NOX waiting for a block, a listing signed.
pub fn filled() -> State {
    let mut s = empty();
    let nox = Some((1, 150_000_000_000_000_000_000));
    let ledger = &mut s.broadcast.sent;
    ledger.list.push(sent(1, 3_600 * 3, None, Fate::Confirmed { ok: true }));
    ledger.list.push(sent(2, 40, nox, Fate::Waiting));
    let listing = sent(3, 600, None, Fate::InBlock { block: 26_628_540, ok: true });
    ledger.publisher.push(listing.hash);
    ledger.list.push(listing);
    /* Another account's, not this one's: not listed. */
    let mut other = sent(6, 20, None, Fate::Waiting);
    other.from = [0x11; 20];
    ledger.list.push(other);
    s
}

/// More than one window holds.
pub fn many() -> State {
    let mut s = empty();
    for n in 1..=30 {
        s.broadcast.sent.list.push(sent(n, i64::from(n), None, Fate::Confirmed { ok: true }));
    }
    s
}

/// One reverted and one dropped, on the Private side.
pub fn failed() -> State {
    let mut s = empty();
    s.side = Side::Private;
    let usdc = Some((2, 25_500_000));
    s.broadcast.sent.list.push(sent(4, 900, usdc, Fate::Confirmed { ok: false }));
    s.broadcast.sent.list.push(sent(5, 120, None, Fate::Dropped));
    s
}

/// Activity has nothing to press beyond the column.
pub fn activity_presses() {
    assert_eq!(presses(&filled()), column(Side::Ethereum));
    assert_eq!(presses(&failed()), column(Side::Private));
}
