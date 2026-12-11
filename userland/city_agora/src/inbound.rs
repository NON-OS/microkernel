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
//! What a frame that arrives does: a greeting is remembered, an ask is
//! answered or refused as the user decided, a part is laid and the next
//! ask made when a run of parts is in, a refusal is kept, a message is
//! recorded. A visit served, a visit completed and a message heard become
//! notes for the log of the city.

use alloc::vec::Vec;

use crate::agora::{Agora, Note, Send};
use crate::decode::decode;
use crate::frame::{Body, PART_MAX};
use crate::visit::{answer, PARTS_PER_ASK};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub notes: Vec<Note>,
    pub sends: Vec<Send>,
    /// Reviews from peers, for the market of this machine to check.
    pub reviews: Vec<Vec<u8>>,
}

/// The log of this city, for answering asks: its id, its bytes, its records.
pub struct Own<'a> {
    pub log_id: [u8; 16],
    pub log: &'a [u8],
    pub records: u64,
}

impl Agora {
    /// Handles one message net.nym delivered; what is not an Agora frame
    /// does nothing.
    pub fn on_message(&mut self, bytes: &[u8], own: &Own<'_>, now: u64) -> Outcome {
        let mut out = Outcome::default();
        let Ok(frame) = decode(bytes) else { return out };
        match frame.body {
            Body::Hello { from, log_id, records, name } => {
                let peer = self.meet(from, now);
                peer.log_id = log_id;
                peer.records = records;
                peer.name = name;
            }
            Body::VisitAsk { from, log_id, offset } => {
                self.meet(from, now);
                let served = log_id == own.log_id && self.open;
                let parts = answer(log_id, own.log, offset, served, frame.request);
                out.sends.extend(parts.into_iter().map(|f| (from, f)));
                if served && offset == 0 {
                    out.notes.push(Note::Visit {
                        inbound: true,
                        peer: from.peer(),
                        city: log_id,
                        through_seq: own.records,
                    });
                }
            }
            Body::VisitPart { log_id, offset, total, data } => {
                self.part(log_id, offset, total, &data, &mut out)
            }
            // Only a visit open here is refused: any peer can send this, and
            // a list grown for logs never asked about would fill the City.
            Body::VisitRefused { log_id } => {
                if self.visits.remove(&log_id).is_some() && !self.refused.contains(&log_id) {
                    self.refused.push(log_id);
                }
            }
            Body::Message { from, text } => {
                self.meet(from, now);
                let digest = nonos_hash::sha256(bytes);
                out.notes.push(Note::Message { inbound: true, peer: from.peer(), digest, text });
            }
            // Not met: a review never pushes a peer out of the list.
            Body::Review { from, record } => {
                if self.carry.take(from.peer(), &record, now) {
                    out.reviews.push(record);
                }
            }
        }
        out
    }

    fn part(&mut self, log_id: [u8; 16], offset: u64, total: u64, data: &[u8], out: &mut Outcome) {
        let Some((peer, visit, asked)) = self.visits.get_mut(&log_id) else { return };
        let was_complete = visit.complete();
        if visit.take(log_id, offset, total, data).is_err() {
            self.visits.remove(&log_id);
            return;
        }
        let (peer, asked) = (*peer, *asked);
        if visit.complete() && !was_complete {
            let through = visit.proven_records().saturating_sub(1);
            out.notes.push(Note::Visit {
                inbound: false,
                peer: peer.peer(),
                city: log_id,
                through_seq: through,
            });
        }
        let window_end = asked + (PARTS_PER_ASK * PART_MAX) as u64;
        if !visit.complete() && visit.wanted() >= window_end.min(total) {
            out.sends.extend(self.visit(peer, log_id));
        }
    }
}
