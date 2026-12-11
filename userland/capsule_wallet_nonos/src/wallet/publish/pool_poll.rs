// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Send one read per tick for the publisher pool pages.

use alloc::vec::Vec;
use nonos_settle_proto::PoolSource;

use super::pool_page::PoolPage;
use super::sending::Asked;
use crate::wallet::{
    chain,
    state::{State, VIEW_PUBLISHER},
};

/// Select independent state for Settlement or Escrow.
pub(crate) fn slot(source: PoolSource) -> usize {
    match source {
        PoolSource::Settlement => 0,
        PoolSource::Escrow => 1,
    }
}

/// Read the first page, read older epochs, or retry a refusal.
pub(crate) fn press(state: &mut State, source: PoolSource) {
    let chain = chain::current().id;
    let account = state.acct.address;
    if source.pin(chain).is_none() || matches!(state.publisher.asked, Some(Asked::Pool(_))) {
        return;
    }
    let page = &mut state.publisher.pool_pages[slot(source)];
    match page {
        Some(page) if page.matches(chain, account) => page.advance(),
        _ => *page = PoolPage::new(source, chain, account),
    }
}

pub(super) fn ask(state: &State) -> Option<(Asked, Vec<u8>)> {
    if state.view != VIEW_PUBLISHER {
        return None;
    }
    for source in [PoolSource::Settlement, PoolSource::Escrow] {
        let page = &state.publisher.pool_pages[slot(source)];
        if let Some(read) = page
            .as_ref()
            .filter(|page| page.matches(chain::current().id, state.acct.address))
            .and_then(PoolPage::next)
        {
            return Some((Asked::Pool(source), read.encode()?));
        }
    }
    None
}

pub(super) fn took(state: &mut State, source: PoolSource, reply: Result<Vec<u8>, i32>) -> bool {
    let page = &mut state.publisher.pool_pages[slot(source)];
    let Some(page) = page.as_mut().filter(|p| p.matches(chain::current().id, state.acct.address))
    else {
        return false;
    };
    match reply {
        Ok(bytes) => page.accept(&bytes),
        Err(_) => page.refused = true,
    }
    true
}
