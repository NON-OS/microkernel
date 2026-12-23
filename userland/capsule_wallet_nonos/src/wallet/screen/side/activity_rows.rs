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

use crate::wallet::net::last_read::grouped;
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::send::exact::exact_text;
use crate::wallet::send::sent::{Act, Did, Fate, Payee};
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
pub fn fate(f: Fate) -> String {
    match f {
        Fate::Waiting => String::from("Sent, not in a block yet"),
        Fate::InBlock { block, ok: true } => format!("In block {}", grouped(block)),
        Fate::InBlock { ok: false, .. } | Fate::Confirmed { ok: false } => {
            String::from("Reverted: only the fee was spent")
        }
        Fate::Confirmed { ok: true } => String::from("Confirmed"),
        Fate::Replaced => String::from("Replaced by another with its nonce"),
        Fate::Dropped => String::from("Dropped: nothing was paid"),
    }
}

/// The whole transaction id, as a block explorer takes it.
pub fn id(h: &[u8; 32]) -> String {
    let hex: String = h.iter().map(|x| format!("{x:02x}")).collect();
    format!("Transaction 0x{hex}")
}

/// How long ago, from uptime `now`.
pub fn ago(at_ms: i64, now: i64) -> String {
    let s = now.saturating_sub(at_ms).max(0) / 1000;
    match s {
        0..=59 => format!("{s} s ago"),
        60..=3599 => format!("{} min ago", s / 60),
        _ => format!("{} h ago", s / 3600),
    }
}
