// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Reading the pool to the head of the chain, and holding what was read
//! to what the pool itself counts.

use nonos_eth_rpc::{block_pages, LOG_PAGE_BLOCKS};

use crate::pages::{counts, head, page, PAGE_LEAST};
use crate::{Chain, Session, Stop};

/// How often a read is extended when the chain grew while it ran.
const ROUNDS: usize = 4;

/// What a sync read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Synced {
    /// The block read to.
    pub head: u64,
    /// The payments and the transfers read by this sync.
    pub events: u64,
}

impl Session {
    /// Reads the pool from the block after the last one read to the head,
    /// a page at a time; `seen(block, head)` is told after each page. Then
    /// the pool is asked how many payments and transfers it holds: a node
    /// that returned fewer logs than that is refused. A stop for want of an
    /// answer leaves every whole page read; a history that is not the
    /// pool is forgotten whole, and the next sync reads from the deployment.
    pub fn sync(&mut self, chain: &mut dyn Chain, seen: &dyn Fn(u64, u64)) -> Result<Synced, Stop> {
        let read = self.read_to_head(chain, seen);
        if read == Err(Stop::History) {
            self.forget();
        }
        read
    }

    fn read_to_head(
        &mut self,
        chain: &mut dyn Chain,
        seen: &dyn Fn(u64, u64),
    ) -> Result<Synced, Stop> {
        let (mut top, mut events) = (head(chain)?, 0u64);
        let mut width = LOG_PAGE_BLOCKS;
        for _ in 0..ROUNDS {
            while let Some((from, to)) = block_pages(self.next, top, width).next() {
                let read = match page(chain, &self.pool.address, (from, to)) {
                    // Nodes cap the blocks of a page, each at its own width.
                    Err(Stop::Refused) if width > PAGE_LEAST => {
                        width = PAGE_LEAST;
                        continue;
                    }
                    read => read?,
                };
                events = events.saturating_add(self.read(&read)?);
                self.next = to.saturating_add(1);
                seen(to, top);
            }
            // The counts are of `top`, the block the logs were read to, so
            // a block mined after the logs were read does not show as a
            // history that is not the pool.
            let pool = counts(chain, &self.pool.address, top)?;
            let now = head(chain)?;
            if pool == (self.view.tree().count(), self.paid) {
                return Ok(Synced { head: top, events });
            }
            if now == top {
                return Err(Stop::History);
            }
            top = now;
        }
        Err(Stop::History)
    }
}
