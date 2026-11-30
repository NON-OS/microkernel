// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The consent gate for a runtime-installed third-party app: its Launchpad
//! tile, or a Terminal naming it, raises a modal instead of launching.
//! Approve runs the app; any other click, Cancel included, dismisses it. A
//! prompt a Terminal raised takes the narrower answers of consent_guard.rs. Geometry lives here as the
//! single source of truth the paint pass hit-tests against.

use nonos_libc::mk_uptime_ms;

use super::consent_rect::approve_rect;
use crate::render::layout::Rect;
use crate::server::repaint::repaint;
use crate::state::ctx::consent_guard::{counts, Via};
use crate::state::dialog_keys::Choice;
use crate::state::Context;

pub(crate) fn click(ctx: &mut Context, px: u32, py: u32) -> bool {
    if ctx.pending.pending_consent.is_none() {
        return false;
    }
    let approve = hit(approve_rect(ctx.width, ctx.height), px, py);
    if counts(ctx.pending.consent_raised, mk_uptime_ms(), Via::Click, approve) {
        answer(ctx, if approve { Choice::Act } else { Choice::Leave });
    }
    true
}

/// A key's answer, Enter or Esc on the prompt: a prompt a Terminal raised is
/// declined by a key but never approved by one (consent_guard.rs).
pub(crate) fn key(ctx: &mut Context, choice: Choice) {
    if counts(ctx.pending.consent_raised, mk_uptime_ms(), Via::Key, choice == Choice::Act) {
        answer(ctx, choice);
    }
}

/// Approve launches the app; Cancel, Esc or a press outside does not.
pub(crate) fn answer(ctx: &mut Context, choice: Choice) {
    ctx.dialog_focus.reset();
    ctx.pending.consent_raised = None;
    if let Some(name) = ctx.pending.pending_consent.take() {
        if choice == Choice::Act {
            super::installed_launch::launch(ctx, &name);
        }
    }
    repaint(ctx);
}

fn hit(r: Rect, px: u32, py: u32) -> bool {
    px >= r.x && px < r.x + r.width && py >= r.y && py < r.y + r.height
}
