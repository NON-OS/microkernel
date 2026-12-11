// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The one call that trusts a key: OP_TRUST_LOCAL to `market.index`, framed
//! and checked by `nonos_market_proto` as the Marketplace frames its calls.
//! The market takes it only from the pid that owns `desktop_shell`.

use nonos_libc::ipc_call;
use nonos_libc::slice::service::service_lookup_into;
use nonos_market_proto::{HDR_LEN, SERVICE, STATUS_LEN};

use crate::state::trust_ask::{trust_frame, trust_status, KEY_LEN};

/// Long enough for the market to write its trust list.
const TIMEOUT_MS: u64 = 1500;

fn market_port() -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(SERVICE, Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0 && port != 0).then_some(port)
}

/// The status the market answered, or None when it is not there or did
/// not answer.
pub(super) fn trust(key: &[u8; KEY_LEN], request_id: u32) -> Option<i32> {
    let port = market_port()?;
    let tx = trust_frame(key, request_id)?;
    let mut rx = [0u8; HDR_LEN + STATUS_LEN];
    let got = usize::try_from(ipc_call(u64::from(port), &tx, &mut rx, TIMEOUT_MS)).ok()?;
    trust_status(rx.get(..got)?, request_id)
}
