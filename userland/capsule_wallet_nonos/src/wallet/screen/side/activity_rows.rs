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

//! One row of Activity from a transaction the ledger holds: what it moved,
//! what became of it, its hash, and how long ago it was sent.

use alloc::format;
use alloc::string::String;

use crate::wallet::net::last_read::grouped;
use crate::wallet::send::sent::{Fate, Sent};
use crate::wallet::send::{asset_name, decimals};

/// `v` base units of `places` decimals to at most six places, its fraction
/// cut and its trailing zeros dropped.
pub fn dec6(v: u128, places: u32) -> String {
    let one = 10u128.pow(places);
    let keep = places.min(6);
    let part = (v % one) / 10u128.pow(places - keep);
    let text = format!("{}.{:0w$}", v / one, part, w = keep as usize);
    String::from(text.trim_end_matches('0').trim_end_matches('.'))
}

/// What it moved: a token and its amount, else the most ETH it can take.
pub fn what(s: &Sent, listing: bool) -> String {
    if listing {
        return String::from("Listing signed");
    }
    match s.token {
        Some((asset, units)) => format!("{} {}", dec6(units, decimals(asset)), asset_name(asset)),
        None => format!("At most {} ETH", dec6(s.eth_cost, 18)),
    }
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

/// The hash's head and tail.
pub fn hash(h: &[u8; 32]) -> String {
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    format!("0x{}\u{2026}{}", hex(&h[..4]), hex(&h[30..]))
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
