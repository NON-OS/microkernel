// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(feature = "desktop-dock")]

//! Keystrokes typed into the Launchpad search field. The codes and the length
//! cap match the inline-rename field so the two text inputs of the shell share one
//! contract.

use crate::render::launchpad::{page_cols, page_slice, rebuild};
use crate::server::repaint::repaint;
use crate::state::launchpad_pick::{step, typed};
use crate::state::Context;

const KEY_BACKSPACE: u32 = 0x08;
const KEY_ENTER: u32 = 0x0D;
const KEY_ESC: u32 = 0x1B;
const MAX_QUERY: usize = 64;

/// Ctrl+V in the search: the first line of the clipboard, appended to the query.
pub fn paste(ctx: &mut Context) {
    let mut query = core::mem::take(&mut ctx.launchpad_ui.launchpad_query);
    let changed = crate::server::paste::paste_into(ctx, &mut query, MAX_QUERY);
    ctx.launchpad_ui.launchpad_query = query;
    if changed {
        ctx.launchpad_ui.launchpad_page = 0;
        rebuild(ctx);
    }
    repaint(ctx);
}

/// A key-down for the open Launchpad, `flags` its modifiers: an arrow moves
/// the selection, Enter launches it, and only a key that types text edits
/// the search.
pub fn key(ctx: &mut Context, code: u32, flags: u16) {
    let (sel, count) = (ctx.launchpad_ui.launchpad_sel, page_slice(ctx).len());
    if let Some(next) = step(sel.unwrap_or(0), count, page_cols(ctx), code) {
        if count > 0 && sel != Some(next) {
            ctx.launchpad_ui.launchpad_sel = Some(next);
            repaint(ctx);
        }
        return;
    }
    match code {
        KEY_ESC => {
            if ctx.launchpad_ui.launchpad_query.is_empty() {
                super::launchpad::close(ctx);
                return;
            }
            ctx.launchpad_ui.launchpad_query.clear();
        }
        KEY_ENTER => {
            super::launchpad::launch_selected(ctx);
            return;
        }
        KEY_BACKSPACE => {
            ctx.launchpad_ui.launchpad_query.pop();
        }
        _ => {
            if ctx.launchpad_ui.launchpad_query.len() >= MAX_QUERY {
                return;
            }
            match typed(flags, code) {
                Some(ch) => ctx.launchpad_ui.launchpad_query.push(ch),
                None => return,
            }
        }
    }
    ctx.launchpad_ui.launchpad_page = 0;
    rebuild(ctx);
    repaint(ctx);
}
