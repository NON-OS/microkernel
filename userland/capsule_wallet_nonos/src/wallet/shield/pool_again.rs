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
//! What the Shield answers for a deposit or a spend of the pool
//! What a landed transfer of the depth 26 pool says, and how one that
//! reverted is proved again. An insert takes the oldest payments waiting
//! of every wallet, so it says what it did for this account (the shield's
//! `mine` and `left`). A payment, a withdrawal or an insert proved on the
//! pool as it was reverts when another transfer lands first: nothing moved,
//! and one press reads the pool and proves the same form again. Pure, so the
//! wallet screen proofs run it on the host.

use shield_wire::field;

use crate::wallet::state::shield_ui::{Kind, SHIELD_REVIEW, SHIELD_SEND, SHIELD_WITHDRAW};

pub const INSERTED_ALL: &str = "Inserted. What was waiting for this account can be spent now.";
pub const INSERTED_PART: &str = "Inserted. Part of what was waiting for this account can be \
                                 spent now; the rest waits for the next insert.";
pub const INSERTED_OTHERS: &str = "Inserted the oldest payments waiting, none of them this \
                                   account's. Its own still wait for the next insert.";
pub const INSERTED_UNTOLD: &str = "Inserted. The pool is read again to show what can be spent now.";
pub const NOTHING_WAITS: &str =
    "Nothing of this account waits to be inserted any more: another transfer inserted it.";
pub const REVERTED: &str = "The transaction reverted, so nothing moved.";
pub const REVERTED_PROOF: &str = "The transaction reverted, so nothing moved: another \
                                  transfer most likely reached the pool first. Prove again \
                                  reads the pool and proves the same again.";

/// This account's payments an insert put in the tree and left waiting,
/// from the shield's answer; None when it did not say.
pub fn inserted_from(body: &str) -> Option<(u32, u32)> {
    let n = |k| field(body, k).and_then(|v| v.parse().ok());
    Some((n("mine")?, n("left")?))
}

/// What an insert that landed says.
pub fn inserted_said(own: Option<(u32, u32)>) -> &'static str {
    match own {
        None => INSERTED_UNTOLD,
        Some((0, _)) => INSERTED_OTHERS,
        Some((_, 0)) => INSERTED_ALL,
        Some(_) => INSERTED_PART,
    }
}

/// The form a reverted transfer of `kind` is proved again from: None for a
/// deposit or a claim, which carry no proof of the pool's state.
pub fn again_on(kind: Kind) -> Option<u8> {
    match kind {
        Kind::Send => Some(SHIELD_SEND),
        Kind::Withdraw => Some(SHIELD_WITHDRAW),
        Kind::Insert => Some(SHIELD_REVIEW),
        _ => None,
    }
}

/// What a reverted transfer of `kind` says.
pub fn reverted(kind: Kind) -> &'static str {
    if again_on(kind).is_some() {
        REVERTED_PROOF
    } else {
        REVERTED
    }
}
