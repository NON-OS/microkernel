// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One call to `market.index`, for the asks the shell answers for the
//! person: trust a key, post a review. The market takes both only from the
//! pid that owns `desktop_shell`.

use nonos_libc::ipc_call;
use nonos_libc::slice::service::service_lookup_into;
use nonos_market_proto::SERVICE;

/// Long enough for the market to write its trust list or its reviews.
const TIMEOUT_MS: u64 = 1500;

fn market_port() -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(SERVICE, Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0 && port != 0).then_some(port)
}

/// The bytes the market answered into `rx`, or None when it is not there
/// or did not answer.
pub(crate) fn call<'a>(tx: &[u8], rx: &'a mut [u8]) -> Option<&'a [u8]> {
    let port = market_port()?;
    let got = usize::try_from(ipc_call(u64::from(port), tx, rx, TIMEOUT_MS)).ok()?;
    rx.get(..got)
}
