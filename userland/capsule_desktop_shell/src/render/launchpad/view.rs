// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The one ordered list of Launchpad entries that is on screen, so the
//! painter and the hit-test can never disagree about what a cell holds.

use super::cells::{cols, per_page};
use super::hit::{target, Target};
use crate::state::{Context, LAUNCHER_APPS, TOOL_APPS};

fn matches(label: &[u8], query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let q = query.as_bytes();
    if q.len() > label.len() {
        return false;
    }
    let fold = |b: u8| b.to_ascii_lowercase();
    label.windows(q.len()).any(|w| w.iter().map(|&b| fold(b)).eq(q.iter().map(|&b| fold(b))))
}

pub(crate) fn label_of(ctx: &Context, t: Target) -> &[u8] {
    match t {
        Target::App(a) => LAUNCHER_APPS[a].label,
        Target::Tool(t) => TOOL_APPS[t].label,
        Target::Installed(i) => {
            ctx.store_apps.installed_apps.get(i).map(|n| n.as_slice()).unwrap_or(b"")
        }
        Target::Package(i) => ctx.store_apps.pkg_files.get(i).map(|n| n.as_bytes()).unwrap_or(b""),
    }
}

pub(crate) fn rebuild(ctx: &mut Context) {
    let installed = ctx.store_apps.installed_apps.len();
    let packages = ctx.store_apps.pkg_files.len();
    let total = LAUNCHER_APPS.len() + TOOL_APPS.len() + installed + packages;
    let mut next = alloc::vec::Vec::with_capacity(total);
    for i in 0..total {
        let t = target(i, installed, packages);
        if matches(label_of(ctx, t), &ctx.launchpad_ui.launchpad_query) {
            next.push(t);
        }
    }
    ctx.launchpad_ui.launchpad_view = next;
    ctx.launchpad_ui.launchpad_sel = None;
    let last = pages(ctx).saturating_sub(1);
    if ctx.launchpad_ui.launchpad_page > last {
        ctx.launchpad_ui.launchpad_page = last;
    }
}

/// The results to a row of the grid.
pub(crate) fn page_cols(ctx: &Context) -> usize {
    cols(ctx.width) as usize
}

pub(crate) fn pages(ctx: &Context) -> usize {
    let cap = per_page(ctx.width, ctx.height).max(1);
    ctx.launchpad_ui.launchpad_view.len().div_ceil(cap).max(1)
}

pub(crate) fn page_slice(ctx: &Context) -> &[Target] {
    let cap = per_page(ctx.width, ctx.height).max(1);
    let start = ctx.launchpad_ui.launchpad_page * cap;
    let end = (start + cap).min(ctx.launchpad_ui.launchpad_view.len());
    if start >= ctx.launchpad_ui.launchpad_view.len() {
        return &[];
    }
    &ctx.launchpad_ui.launchpad_view[start..end]
}
