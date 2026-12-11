// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Raise the review prompt for a well formed ask from the Marketplace, and
//! answer the store at once: the prompt waits on the person, not the store.

use nonos_libc::mk_uptime_ms;

use crate::protocol::{Request, E_BUSY, E_INVAL, E_PERM};
use crate::server::handlers::instances::each_live_pid;
use crate::server::respond;
use crate::server::trusted_band::wants_band;
use crate::state::review_ask::{check, Refusal};
use crate::state::Context;

const STORE: &[u8] = b"app.store";

fn from_store(sender: u32) -> bool {
    sender != 0 && each_live_pid(STORE, |pid| pid == sender)
}

pub fn handle(ctx: &mut Context, sender: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let busy = ctx.pending.asked() || wants_band(ctx);
    let ask = match check(from_store(sender), body, busy, mk_uptime_ms()) {
        Ok(ask) => ask,
        Err(why) => {
            let errno = match why {
                Refusal::NotStore => E_PERM,
                Refusal::Malformed => E_INVAL,
                Refusal::Busy => E_BUSY,
            };
            let _ = respond::status(sender, req, errno, tx);
            return;
        }
    };
    let _ = respond::status(sender, req, 0, tx);
    ctx.pending.review_ask = Some(ask);
    crate::server::grabs::sync(ctx);
    crate::server::repaint::repaint(ctx);
}
