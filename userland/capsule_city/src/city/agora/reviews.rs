// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The reviews the City carries on each look: those peers sent go to the
//! market of this machine, and those written here go to the peers, asked
//! of the market once a minute and sent a few at a time (city_agora carry).

use alloc::vec::Vec;

use city_agora::{Agora, Send};

use super::market::Market;

/// How often the reviews written here are asked of the market again.
const ASK_MS: u64 = 60_000;

#[derive(Default)]
pub struct Reviews {
    market: Option<Market>,
    asked_at: Option<u64>,
    mine: Vec<Vec<u8>>,
    /// Reviews from peers the market kept, and those it did not.
    pub kept: u32,
    pub not_kept: u32,
}

impl Reviews {
    /// Put what peers sent, then the frames that carry the reviews written
    /// here to the peers that have not had them.
    pub fn carry(&mut self, agora: &mut Agora, from_peers: Vec<Vec<u8>>, t: u64) -> Vec<Send> {
        if self.market.is_none() {
            self.market = Market::find();
        }
        let Some(market) = self.market.as_mut() else { return Vec::new() };
        for record in from_peers {
            match market.put(&record) {
                Some(0) => self.kept = self.kept.saturating_add(1),
                Some(_) => self.not_kept = self.not_kept.saturating_add(1),
                None => {
                    // Not there now: found again on the next look.
                    self.market = None;
                    return Vec::new();
                }
            }
        }
        let due = self.asked_at.is_none_or(|at| t < at || t - at >= ASK_MS);
        if due {
            self.asked_at = Some(t);
            if let Some(mine) = market.mine() {
                self.mine = mine;
            }
        }
        agora.share(&self.mine, t)
    }
}
