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

//! One row of Activity from a transaction the ledger holds: what it did to
//! the last digit, who it paid, what became of it, the most its fee can
//! come to, its id, and how long ago it was sent.

use alloc::format;
use alloc::string::String;

use crate::wallet::history::{Seen, Way};
use crate::wallet::net::last_read::grouped;
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::send::exact::exact_text;
use crate::wallet::send::sent::{Act, Did, Fate, Payee, Sent, Word};
use crate::wallet::send::{asset_name, decimals};

/// What it did, with the exact amount and coin where it moved any.
pub fn what(d: &Did) -> String {
    let sum = format!("{} {}", exact_text(d.amount, decimals(d.asset)), asset_name(d.asset));
    match d.act {
        Act::Pay => format!("Payment of {sum}"),
        Act::PayPrivately => format!("Private payment of {sum}"),
        Act::Withdraw => format!("Withdrawal of {sum}"),
        Act::Deposit => format!("Deposit of {sum}"),
        Act::Insert => String::from("Insert of the waiting payments"),
        Act::AllowPool => format!("Approval for the pool to take {sum}"),
        Act::AllowStaking => format!("Approval for staking to take {sum}"),
        Act::Stake => format!("Stake of {sum}"),
        Act::Unstake => String::from("Close of a stake"),
        Act::Publish => String::from("Publisher call"),
        Act::Dispute => String::from("Dispute of an order"),
        Act::Refund => String::from("Refund of an order"),
        Act::Settle => String::from("Settlement of a private payment"),
        Act::Claim => format!("Claim of {sum} the pool kept"),
    }
}

/// Who it paid, or the contract it called.
pub fn to(p: &Payee) -> String {
    match p {
        Payee::Account(a) => format!("To {}", checksummed_text(a)),
        Payee::Private(head, tail) => {
            let part = |b| String::from_utf8_lossy(b).into_owned();
            format!("To {}\u{2026}{}", part(head.as_slice()), part(tail.as_slice()))
        }
    }
}

/// The most its fee can come to: the one figure that is not exact.
pub fn fee(d: &Did) -> String {
    format!("Network fee, at most {} ETH", exact_text(d.fee_cap, 18))
}

/// What became of it, as the ledger last judged it.
pub fn fate(s: &Sent) -> String {
    match s.fate {
        Fate::Waiting if s.word == Word::Sending => String::from("Sending"),
        Fate::Waiting if s.word == Word::Unknown => String::from("Not known yet"),
        Fate::Waiting => String::from("Sent, not in a block yet"),
        Fate::InBlock { block, ok: true } => format!("In block {}", grouped(block)),
        Fate::InBlock { ok: false, .. } | Fate::Confirmed { ok: false } => {
            String::from("Reverted: only the fee was spent")
        }
        Fate::Confirmed { ok: true } => String::from("Confirmed"),
        Fate::NotSent => String::from("Not sent: nothing was paid"),
        Fate::Replaced => String::from("Replaced by another with its nonce"),
        Fate::Dropped => String::from("Dropped: nothing was paid"),
    }
}

/// The once-only address that sent it, when the account did not.
pub fn signer(s: &Sent) -> Option<String> {
    s.signer.map(|a| format!("From {}, an address used once", checksummed_text(&a)))
}

/// The whole transaction id, as a block explorer takes it.
pub fn id(h: &[u8; 32]) -> String {
    let hex: String = h.iter().map(|x| format!("{x:02x}")).collect();
    format!("Transaction 0x{hex}")
}

/// `s` seconds ago.
pub fn ago(s: u64) -> String {
    match s {
        0..=59 => format!("{s} s ago"),
        60..=3599 => format!("{} min ago", s / 60),
        3600..=172_799 => format!("{} h ago", s / 3600),
        _ => format!("{} days ago", s / 86_400),
    }
}

/// When, from unix seconds `at` and `now`, either 0 when not known.
pub fn when(at: u64, now: u64) -> String {
    match (at, now) {
        (0, _) | (_, 0) => String::from("time not known"),
        _ => ago(now.saturating_sub(at)),
    }
}

/// A row the wallet read: what came or went and where that was read, then
/// from whom, and which block holds it.
pub fn came(s: &Seen) -> [(String, String); 2] {
    let sum = format!("{} {}", exact_text(s.amount, decimals(s.asset)), asset_name(s.asset));
    let (pool, chain) = ("Read from the pool", "Read from the chain");
    let (head, from, read) = match s.way {
        Way::PoolPublic(_) => {
            (format!("Arrived in the pool, {sum}"), String::from("Paid in public"), pool)
        }
        Way::PoolPrivate(_) => (
            format!("Private payment received, {sum}"),
            String::from("Who paid it is not known"),
            pool,
        ),
        Way::TokenIn(a) => {
            (format!("Received {sum}"), format!("From {}", checksummed_text(&a)), chain)
        }
        Way::TokenOut(a) => (format!("Sent {sum}"), format!("To {}", checksummed_text(&a)), chain),
    };
    [(head, String::from(read)), (from, format!("Block {}", grouped(s.block)))]
}

/// When a row that was read happened: worked out from its block.
pub fn told(s: &Seen, now: u64) -> String {
    match when(s.at_s, now) {
        day if s.at_s != 0 && now != 0 => format!("About {day}, by its block"),
        _ => String::from("Its day is not known: the clock was not set"),
    }
}
