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

//! `note_control`: classify a gateway clear-text JSON control message and trace its
//! `message` or `type`, quoted to at most 56 bytes.

use super::said::said;
pub use super::said::Said;
use crate::json::{find_key, read_string};
use crate::trace;

/// Longest slice of a gateway message worth putting in a line.
const QUOTE_MAX: usize = 56;

/// Report what a gateway said in the clear, and what kind of thing it was.
///
/// Control messages are JSON, not blobs, and they are where a gateway
/// explains itself: a refused packet, an exhausted allowance, a session it no
/// longer recognises. Running them through the blob parser turned every one
/// of them into the same authentication failure, so the explanation for a
/// send going nowhere was thrown away each time it arrived.
pub fn note_control(text: &[u8]) -> Said {
    let kind = field(text, "type");
    let what = said(text, kind.as_deref());
    if what == Said::OutOfAllowance {
        trace::say(b"gateway refused the packet, no allowance left");
        return what;
    }
    if let Some(message) = field(text, "message") {
        quote(b"gateway says", message.as_bytes());
    } else if kind.as_deref() == Some("send") {
        // The gateway's word for each packet it took: counted, not said.
        trace::tally::count(trace::tally::Kind::GatewaySend);
    } else if let Some(kind) = kind.as_ref() {
        quote(b"gateway control", kind.as_bytes());
    } else {
        quote(b"gateway control, unread", text);
    }
    what
}

fn field(text: &[u8], key: &str) -> Option<alloc::string::String> {
    read_string(text, find_key(text, key)?)
}

fn quote(stage: &[u8], body: &[u8]) {
    // A cut mid-character still reads as a message, and the alternative is
    // dropping the line that says what went wrong.
    trace::say_text(stage, &body[..body.len().min(QUOTE_MAX)]);
}
