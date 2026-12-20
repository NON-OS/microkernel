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
//! Settle answers to the LISTING and FETCH of the plan, believed only from
//! the registry pid of settle, as the op and request id in flight. Any other
//! frame of settle is left to the bond and work caches.

use nonos_settle_proto::{async_answer, parse_listing_reply, Page, ReplyError};
use nonos_settle_proto::{OP_FETCH, OP_LISTING};

use super::{checked, Follower, Paged};
use crate::boot_index::say;
use crate::chain_hosts::Host;
use crate::store::{NotFollowed, Store};
use crate::verify::Verifier;

impl Follower {
    /// Whether `rx` answered the ask in flight; taken here if so.
    pub fn on_frame<V: Verifier>(
        &mut self,
        (sender, rx): (u32, &[u8]),
        store: &mut Store,
        verifier: &V,
        now_ms: u64,
    ) -> bool {
        let Some(p) = self.pending.as_ref() else { return false };
        let op = if p.listing.is_some() { OP_LISTING } else { OP_FETCH };
        let body = match async_answer(rx, sender, p.pid, op, p.req) {
            Err(ReplyError::Stale | ReplyError::Foreign) => return false,
            Ok(body) => Some(body),
            Err(ReplyError::Status(_)) => None,
        };
        match self.pending.take().and_then(|p| p.listing) {
            Some(f) => {
                let rows = body.and_then(|b| parse_listing_reply(b, &f.listing));
                self.plan.on_listing(&f, rows, now_ms / 1000);
            }
            None => match self.plan.on_page(body.and_then(Page::parse)) {
                Paged::More(ask) => self.send(ask, now_ms),
                Paged::Whole(row, bytes) => {
                    let release = checked(&Host, &row, &bytes);
                    let kept = release.map(|r| store.follow_release(&row.id, r, verifier));
                    say(match kept {
                        Some(Ok(())) => b"[MARKET] followed a release the chain proves\n",
                        None => b"[MARKET] refused fetched bytes the chain does not prove\n",
                        Some(Err(NotFollowed::Refused)) => {
                            b"[MARKET] refused a release not signed by its listing key\n"
                        }
                        Some(Err(
                            NotFollowed::Held | NotFollowed::NoListing | NotFollowed::Full,
                        )) => b"[MARKET] kept no release: held, no longer local, or full\n",
                    });
                }
                Paged::Ended => {}
            },
        }
        true
    }
}
