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
//! What the notes of the Agora become in the log of the city: a message to or from a
//! peer, or a visit made or served.

use city_agora::Note;
use nonos_eventlog::{Event, LogWriter, Message, PeerVisit};

/// The record a note becomes in the log of the city.
pub fn write(log: &mut LogWriter, t: u64, note: &Note) {
    let event = match note {
        Note::Message { inbound, peer, digest, text } => {
            Event::Message(Message { inbound: *inbound, peer: *peer, digest: *digest, text })
        }
        Note::Visit { inbound, peer, city, through_seq } => Event::PeerVisit(PeerVisit {
            inbound: *inbound,
            peer: *peer,
            city: *city,
            through_seq: *through_seq,
        }),
    };
    // A record the log refuses (text past its limit) is not written.
    let _ = log.append(t, &event);
}
