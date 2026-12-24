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

//! Which listings the wallet buys, and what the store says once it asked
//! (B8, the plan, v1.4.40): an escrow listing whose price its publisher and
//! payee both stand behind goes to the wallet by name, through the meter
//! mailbox; the wallet reads the terms from the market itself. So does a
//! work sale the market says this machine has not bought yet.

use nonos_payment_proto::{Names, Ready, EAGAIN};

use super::asked::Asked;
use super::listing::Listing;
use super::price::{ESCROW, VOUCHER, WORK};
use super::verdict::Verdict;

/// Whether Enter on `l` hands its purchase to the wallet: a trusted escrow
/// price, or a trusted voucher price not installed yet, whose channel the
/// wallet opens (v1.4.43), or a trusted work sale not bought yet.
pub fn by_wallet(l: &Listing) -> bool {
    let voucher = |mode| mode == VOUCHER && l.progress.uninstalled();
    let work = |mode| mode == WORK && to_buy(l);
    l.known
        .price
        .is_some_and(|p| p.trusted && (p.mode == ESCROW || voucher(p.mode) || work(p.mode)))
}

/// Whether the market says `l` is a work sale this machine has yet to buy.
pub fn to_buy(l: &Listing) -> bool {
    l.known.readiness.is_some_and(|r| Verdict::of(&r) == Verdict::ToBuy)
}

/// Whether a purchase of `l` becomes an order the store then follows.
pub fn ordered(l: &Listing) -> bool {
    l.known.price.is_some_and(|p| p.mode == ESCROW)
}

/// A call to the meter that ran out of time (the kernel's ETIMEDOUT): the
/// meter was busy, and may still take what was sent after the store stopped
/// waiting.
pub const LATE: i32 = -110;

/// The error of a meter call that got no reply: LATE when it ran out of
/// time, EAGAIN when there was no meter to answer.
pub fn unanswered(rc: i64) -> i32 {
    if rc == LATE as i64 {
        LATE
    } else {
        EAGAIN
    }
}

/// The answer of the meter to 19/0 POST, as the store says it.
pub fn handed(r: Result<(), i32>) -> Asked {
    match r {
        Ok(()) => Asked::InWallet,
        Err(nonos_payment_proto::EBUSY) => Asked::WalletWaiting,
        Err(LATE) => Asked::MeterLate,
        Err(_) => Asked::NoMeter,
    }
}

/// The answer of READY, kept only when its names are the ones this store posted
/// (v1.4.45): a READY left from another purchase never starts an install.
pub fn ours(r: Option<Ready>, posted: Option<&Names>) -> Option<Ready> {
    r.filter(|r| Some(&r.names) == posted)
}
