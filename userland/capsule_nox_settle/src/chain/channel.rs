// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The state of one channel from the four views read on the first host and
//! settled read again on a second. The meter freezes on settled, so the
//! two hosts must agree on it word for word: one host never decides it
//! alone (EIO). A word that is not its type, or a count off, is EPROTO.

use alloc::vec::Vec;

use nonos_settle_proto::{ChannelState, EIO, EPROTO};

use super::words::{word_bool, word_u128, word_u64};

/// `first` is deposited, settled, expiryOf and closed; `again` is settled
/// from the second host.
pub fn channel_of(first: &[Vec<u8>], again: &[Vec<u8>]) -> Result<ChannelState, i32> {
    let [deposited, settled, expiry, closed] = first else { return Err(EPROTO) };
    let [again] = again else { return Err(EPROTO) };
    if again != settled {
        return Err(EIO);
    }
    Ok(ChannelState {
        deposited: word_u128(deposited).ok_or(EPROTO)?,
        settled: word_u128(settled).ok_or(EPROTO)?,
        expiry: word_u64(expiry).ok_or(EPROTO)?,
        closed: word_bool(closed).ok_or(EPROTO)?,
    })
}
