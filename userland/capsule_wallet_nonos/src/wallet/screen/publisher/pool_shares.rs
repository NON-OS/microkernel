// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The read-only fee-pool pages on the publisher screen.

use alloc::{format, string::String};
use nonos_app_skeleton::PaintBuffer;
use nonos_settle_proto::PoolSource;
use nonos_toolkit::widgets::Rect;

use crate::wallet::chain;
use crate::wallet::etna::parts::{fact::fact, quiet::quiet_group};
use crate::wallet::hex_id::hex;
use crate::wallet::nox::NOX_DECIMALS;
use crate::wallet::publish::pool_poll::slot;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::state::State;

pub(super) const ROW_SETTLEMENT_POOLS: u8 = 18;
pub(super) const ROW_ESCROW_POOLS: u8 = 19;

pub(super) fn show(state: &State, fb: &mut PaintBuffer, c: Rect, y: u32) -> u32 {
    let mut h = 0;
    for (source, name, row) in [
        (PoolSource::Settlement, "Settlement pool shares", ROW_SETTLEMENT_POOLS),
        (PoolSource::Escrow, "Escrow pool shares", ROW_ESCROW_POOLS),
    ] {
        h += section(state, source, name, row, fb, c, y + h);
    }
    h
}

fn section(
    state: &State,
    source: PoolSource,
    name: &str,
    row: u8,
    fb: &mut PaintBuffer,
    c: Rect,
    y: u32,
) -> u32 {
    let chain = chain::current().id;
    if source.pin(chain).is_none() || state.acct.address == [0; 20] {
        return 0;
    }
    let page = state.publisher.pool_pages[slot(source)]
        .as_ref()
        .filter(|page| page.matches(chain, state.acct.address));
    let mut h = 0;
    let action = if let Some(page) = page {
        if let Some(last) = page.upper.and_then(|n| n.checked_sub(1)) {
            let period = format!("Epochs {}–{last}", page.lower);
            h += fact(fb, c.x, y + h, c.w, name, &period);
        }
        for share in &page.shares {
            let pool = if share.creator { "Creator pool" } else { "Work pool" };
            let label = format!("{pool}, epoch {}", share.epoch);
            h += fact(fb, c.x, y + h, c.w, &label, &amount(share.amount));
        }
        if page.refused {
            h += fact(fb, c.x, y + h, c.w, name, "Could not read all shares in this page.");
            Some("Retry pool read")
        } else if page.done() {
            if page.shares.is_empty() {
                h += fact(fb, c.x, y + h, c.w, name, "No unclaimed shares in this page.");
            }
            Some(if page.lower == 0 { "Refresh pool shares" } else { "Read older epochs" })
        } else {
            h += fact(fb, c.x, y + h, c.w, name, "Reading pool shares");
            None
        }
    } else {
        Some(name)
    };
    if let Some(action) = action {
        let mut at = [Rect::new(0, 0, 0, 0); 1];
        h += quiet_group(fb, c.x, y + h, c.w, &[(action, true)], &mut at);
        hits::put(Press::Row(row), at[0]);
    }
    h
}

fn amount(word: [u8; 32]) -> String {
    if word[..16] == [0; 16] {
        let mut bytes = [0; 16];
        bytes.copy_from_slice(&word[16..]);
        let value = u128::from_be_bytes(bytes);
        let scale = 10u128.pow(NOX_DECIMALS);
        let integer = value / scale;
        let fraction = value % scale;
        if fraction == 0 {
            return format!("{integer} NOX");
        }
        let fraction = format!("{fraction:018}");
        format!("{integer}.{} NOX", fraction.trim_end_matches('0'))
    } else {
        format!("0x{} NOX atomic units", hex(&word))
    }
}
