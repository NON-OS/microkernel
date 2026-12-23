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

//! The ops of the older pool on Sepolia: the store kept from the words, its
//! notes, its landers and the fresh addresses it hands out. Reached in a
//! development build alone (dispatch.rs).

use shield_wire::*;

use crate::answers::{borrowed, job, now, owned};
use crate::ops;
use crate::secret::opening;

/// Whether `op` is one of them.
pub(crate) fn of_the_older_pool(op: u16) -> bool {
    matches!(
        op,
        OP_STATE
            | OP_OPEN_WORDS
            | OP_OPEN_KEY
            | OP_SYNC
            | OP_REVIEW_SHIELD
            | OP_REVIEW_SIGNED
            | OP_CONFIRM
            | OP_QUOTE
            | OP_SEND
            | OP_WITHDRAW
            | OP_FOLLOW
            | OP_REVIEW_SELF_SETTLE
            | OP_TAKE_BACK
            | OP_FRESH_ADDRESS
            | OP_SIGN_FROM_FRESH
            | OP_SHIELD_FROM_FRESH
    )
}

pub(crate) fn older(op: u16, fields: &[&str]) -> (i32, String) {
    let f = owned(fields);
    match op {
        OP_STATE => now(ops::state()),
        OP_OPEN_WORDS => job("open", opening(f, ops::open_words)),
        OP_OPEN_KEY => job("open", opening(f, ops::open_key)),
        OP_FRESH_ADDRESS if fields.first() == Some(&FRESH_ONCE) => {
            now(crate::fresh_once::fresh_once())
        }
        OP_FRESH_ADDRESS if fields.first() == Some(&FRESH_HANDED) => {
            now(crate::fresh_once::fresh_handed())
        }
        OP_FRESH_ADDRESS if fields.first() == Some(&FRESH_BATCH) => {
            job("scan", move || crate::fresh_once::fresh_batch(&borrowed(&f)))
        }
        OP_FRESH_ADDRESS => now(ops::fresh_address()),
        OP_SYNC => job("sync", ops::sync),
        OP_REVIEW_SHIELD => job("review shield", move || ops::review_shield(&borrowed(&f))),
        OP_REVIEW_SIGNED => job("sign review", move || ops::signed(&borrowed(&f))),
        OP_CONFIRM => job("confirm", move || ops::confirm(&borrowed(&f))),
        OP_QUOTE => job("quote", move || ops::quote(&borrowed(&f))),
        OP_SEND => job("send", move || ops::send(&borrowed(&f))),
        OP_WITHDRAW => job("withdraw", move || ops::withdraw(&borrowed(&f))),
        OP_FOLLOW => job("follow", ops::follow),
        OP_REVIEW_SELF_SETTLE => {
            job("review settle", move || ops::review_self_settle(&borrowed(&f)))
        }
        OP_TAKE_BACK => job("take back", ops::take_back),
        OP_SHIELD_FROM_FRESH if fields.first() == Some(&SHIELD_FRESH_REVIEW) => {
            job("shield fresh", move || crate::shield_fresh::review(&borrowed(&f)))
        }
        OP_SHIELD_FROM_FRESH if fields.first() == Some(&SHIELD_FRESH_CONFIRM) => {
            job("shield fresh", move || crate::shield_fresh::confirm(&borrowed(&f)))
        }
        OP_SIGN_FROM_FRESH => job("sign", move || crate::fresh::sign_from_fresh(&borrowed(&f))),
        _ => (STATUS_MALFORMED, String::new()),
    }
}
