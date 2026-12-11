// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The answer to the trust prompt. Another program raised it, so it takes
//! the answers of consent_guard.rs: nothing at first, then a click on Trust
//! approves it, and a key, Esc or a press outside only declines it.

use nonos_libc::mk_uptime_ms;

use crate::render::sync_toast_layer;
use crate::server::repaint::repaint;
use crate::state::ctx::consent_guard::{counts, Via};
use crate::state::dialog_keys::Choice;
use crate::state::trust_words::{answered, declined};
use crate::state::{Context, NotifyLevel};

/// The answer a press gives.
pub(crate) fn click(ctx: &mut Context, choice: Choice) {
    if takes(ctx, Via::Click, choice) {
        answer(ctx, choice);
    }
}

/// The answer a key gives: never an approval.
pub(crate) fn key(ctx: &mut Context, choice: Choice) {
    if takes(ctx, Via::Key, choice) {
        answer(ctx, choice);
    }
}

fn takes(ctx: &Context, via: Via, choice: Choice) -> bool {
    let raised = ctx.pending.trust_ask.as_ref().map(|ask| ask.raised);
    raised.is_some() && counts(raised, mk_uptime_ms(), via, choice == Choice::Act)
}

/// Trust (or Stop trusting) hands the key to the market and says what it
/// answered; anything else leaves the trust of the key as it was.
fn answer(ctx: &mut Context, choice: Choice) {
    ctx.dialog_focus.reset();
    let Some(ask) = ctx.pending.trust_ask.take() else {
        return;
    };
    let (line, level) = if choice == Choice::Act {
        let status = super::market::trust(&ask.key, ask.revoke, ctx.issue_request_id());
        let level = if status == Some(0) { NotifyLevel::Info } else { NotifyLevel::Error };
        (answered(&ask.name, ask.revoke, status), level)
    } else {
        (declined(ask.revoke).to_vec(), NotifyLevel::Info)
    };
    ctx.toasts.push(&line, level, crate::server::toast_clock::now());
    sync_toast_layer(ctx);
    repaint(ctx);
}
