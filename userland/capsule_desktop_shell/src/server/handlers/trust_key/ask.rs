// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The request that raises the trust prompt, from a window of the
//! Marketplace only (`E_PERM` otherwise, by the pid the kernel stamps on
//! the call). A body that is not a key, a name and a community listing id
//! is `E_INVAL`; a request while another prompt, the hidden screen or the
//! lock is up is `E_BUSY`, and the prompt up is never replaced. The same
//! request with OP_ASK_UNTRUST_KEY raises the prompt to stop trusting it.

use nonos_libc::mk_uptime_ms;

use crate::protocol::{Request, E_BUSY, E_INVAL, E_PERM, OP_ASK_UNTRUST_KEY};
use crate::server::handlers::instances::each_live_pid;
use crate::server::respond;
use crate::server::trusted_band::wants_band;
use crate::state::trust_ask::{check, Refusal};
use crate::state::Context;

const STORE: &[u8] = b"app.store";

fn from_store(sender: u32) -> bool {
    sender != 0 && each_live_pid(STORE, |pid| pid == sender)
}

pub fn handle(ctx: &mut Context, sender: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let busy = ctx.pending.asked() || wants_band(ctx);
    let mut ask = match check(from_store(sender), body, busy, mk_uptime_ms()) {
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
    // Answered first: the prompt waits on the person, the store must not.
    let _ = respond::status(sender, req, 0, tx);
    ask.revoke = req.op == OP_ASK_UNTRUST_KEY;
    ctx.pending.trust_ask = Some(ask);
    crate::server::grabs::sync(ctx);
    crate::server::repaint::repaint(ctx);
}
