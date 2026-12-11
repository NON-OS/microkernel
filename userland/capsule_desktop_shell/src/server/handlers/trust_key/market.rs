// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The one call that trusts a key or stops trusting it: OP_TRUST_LOCAL or
//! OP_UNTRUST_LOCAL to `market.index`, framed and checked by
//! `nonos_market_proto` as the Marketplace frames its calls.

use nonos_market_proto::{HDR_LEN, STATUS_LEN};

use crate::server::handlers::market_call::call;
use crate::state::trust_ask::{trust_frame, trust_status, KEY_LEN};

/// The status the market answered, or None when it is not there or did
/// not answer.
pub(super) fn trust(key: &[u8; KEY_LEN], revoke: bool, request_id: u32) -> Option<i32> {
    let tx = trust_frame(key, revoke, request_id)?;
    let mut rx = [0u8; HDR_LEN + STATUS_LEN];
    trust_status(call(&tx, &mut rx)?, revoke, request_id)
}
