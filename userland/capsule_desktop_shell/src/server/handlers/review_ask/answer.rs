// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Post or Cancel on the review prompt. Only a click posts, after the
//! prompt has been up long enough to be read (consent_guard.rs): a key
//! cancels it but never posts.

use nonos_libc::mk_uptime_ms;
use nonos_market_proto::{HDR_LEN, STATUS_LEN};

use crate::render::sync_toast_layer;
use crate::server::handlers::market_call::call;
use crate::server::repaint::repaint;
use crate::state::ctx::consent_guard::{counts, Via};
use crate::state::dialog_keys::Choice;
use crate::state::review_ask::{write_frame, write_status, ReviewAsk};
use crate::state::review_words::{answered, said, NOT_POSTED};
use crate::state::{Context, NotifyLevel};

pub(crate) fn click(ctx: &mut Context, choice: Choice) {
    if takes(ctx, Via::Click, choice) {
        answer(ctx, choice);
    }
}

pub(crate) fn key(ctx: &mut Context, choice: Choice) {
    if takes(ctx, Via::Key, choice) {
        answer(ctx, choice);
    }
}

fn takes(ctx: &Context, via: Via, choice: Choice) -> bool {
    let raised = ctx.pending.review_ask.as_ref().map(|ask| ask.raised);
    raised.is_some() && counts(raised, mk_uptime_ms(), via, choice == Choice::Act)
}

/// The status the market answered the post with, or None when it is not
/// there or did not answer.
fn post(ask: &ReviewAsk, request_id: u32) -> Option<i32> {
    let tx = write_frame(ask, request_id)?;
    let mut rx = [0u8; HDR_LEN + STATUS_LEN];
    write_status(call(&tx, &mut rx)?, request_id)
}

fn answer(ctx: &mut Context, choice: Choice) {
    ctx.dialog_focus.reset();
    let Some(ask) = ctx.pending.review_ask.take() else {
        return;
    };
    let (line, level) = if choice == Choice::Act {
        let status = post(&ask, ctx.issue_request_id());
        let level = if status == Some(0) { NotifyLevel::Info } else { NotifyLevel::Error };
        (answered(&ask.listing, status), level)
    } else {
        (NOT_POSTED.to_vec(), NotifyLevel::Info)
    };
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(&said(&line));
    ctx.toasts.push(&line, level, crate::server::toast_clock::now());
    sync_toast_layer(ctx);
    repaint(ctx);
}
