// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Which vouchers are owed, from the three words read for each: deposited,
//! settled and closed of its channel. Owed is a channel with something
//! deposited, not closed, settled below the cumulative of the voucher, and
//! at most SETTLED_MAX of them. An answer with a word more or fewer than
//! three a voucher, or a word off its type, is EPROTO, never a voucher
//! quietly left out.

use alloc::vec::Vec;

use nonos_payment_proto::VoucherRecord;
use nonos_settle_proto::{EPROTO, SETTLED_MAX};

use crate::chain::{word_bool, word_u128};

pub fn owed_of(all: &[VoucherRecord], words: &[Vec<u8>]) -> Result<Vec<VoucherRecord>, i32> {
    if words.len() != all.len().saturating_mul(3) {
        return Err(EPROTO);
    }
    let mut out = Vec::new();
    for (r, w) in all.iter().zip(words.chunks_exact(3)) {
        let [deposited, settled, closed] = w else { return Err(EPROTO) };
        let deposited = word_u128(deposited).ok_or(EPROTO)?;
        let settled = word_u128(settled).ok_or(EPROTO)?;
        let closed = word_bool(closed).ok_or(EPROTO)?;
        if deposited > 0 && !closed && r.cumulative > settled && out.len() < SETTLED_MAX {
            out.push(*r);
        }
    }
    Ok(out)
}
