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

//! What the drive service is asked over IPC, and what it answers: the card
//! Files draws for the stick, in words the service already chose, so Files
//! keeps no rule of its own about sticks.
//!
//! A message is a 16-byte header, magic `NODR`, version 1, op, request id
//! and body length, all little-endian; a body not exactly that long is
//! refused. A reply is the same header, a signed 32-bit status (0 or a
//! negated errno), then for a status of 0 the card: its kind, whether
//! Eject is offered, the lengths of the three lines, and the lines.

use alloc::string::String;
use alloc::vec::Vec;

use crate::eject::EjectState;
use crate::stick::Stick;
use crate::watch::{Shown, Watch};
use crate::words::{detail, note, title};

pub const MAGIC: u32 = u32::from_le_bytes(*b"NODR");
pub const VERSION: u16 = 1;
pub const HEADER: usize = 16;
/// The card as it is now.
pub const OP_STATUS: u16 = 1;
/// Eject the stick, then the card as it is after.
pub const OP_EJECT: u16 = 2;

pub const EBADMSG: i32 = -74;
pub const EINVAL: i32 = -22;

/// The longest each line is sent, in bytes; a longer one is cut at a
/// character.
pub const TITLE_MAX: usize = 64;
pub const DETAIL_MAX: usize = 32;
pub const NOTE_MAX: usize = 160;
/// The longest reply.
pub const REPLY_MAX: usize = HEADER + 4 + 6 + TITLE_MAX + DETAIL_MAX + NOTE_MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// No stick in: Files draws no card.
    None,
    /// The kernel grants the service no reads: the card says so and offers
    /// nothing.
    NotOpenable,
    /// A stick, opened or not.
    Drive,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub kind: Kind,
    pub can_eject: bool,
    pub title: String,
    pub detail: String,
    pub note: String,
}

/// The card for what is shown.
pub fn card(shown: &Shown) -> Card {
    let line = note(shown).unwrap_or_default();
    match shown {
        Shown::Empty => Card {
            kind: Kind::None,
            can_eject: false,
            title: String::new(),
            detail: String::new(),
            note: String::new(),
        },
        Shown::NotOpenable => Card {
            kind: Kind::NotOpenable,
            can_eject: false,
            title: String::from(crate::words::NO_LABEL),
            detail: String::new(),
            note: line,
        },
        Shown::Drive(d) => Card {
            kind: Kind::Drive,
            can_eject: d.eject != EjectState::Safe,
            title: String::from(title(d)),
            detail: detail(d),
            note: line,
        },
    }
}

fn header(out: &mut Vec<u8>, op: u16, id: u32, body_len: usize) {
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&id.to_le_bytes());
    out.extend_from_slice(&(body_len as u32).to_le_bytes());
}

/// A request for `op`, which carries no body.
pub fn request(op: u16, id: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER);
    header(&mut out, op, id, 0);
    out
}

/// The header of `msg` and its body: op, id, body.
pub fn read_header(msg: &[u8]) -> Option<(u16, u32, &[u8])> {
    let head = msg.get(..HEADER)?;
    let word = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    let half = |at: usize| u16::from_le_bytes([head[at], head[at + 1]]);
    if word(0) != MAGIC || half(4) != VERSION {
        return None;
    }
    let body = &msg[HEADER..];
    (body.len() == word(12) as usize).then_some((half(6), word(8), body))
}

fn cut(s: &str, most: usize) -> &str {
    let mut end = s.len().min(most);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// A reply of `status` for `op` and `id`, carrying `card` when it is 0.
pub fn reply(op: u16, id: u32, status: i32, card: Option<&Card>) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(&status.to_le_bytes());
    if let (0, Some(c)) = (status, card) {
        let (t, d, n) =
            (cut(&c.title, TITLE_MAX), cut(&c.detail, DETAIL_MAX), cut(&c.note, NOTE_MAX));
        let kind = match c.kind {
            Kind::None => 0u8,
            Kind::NotOpenable => 1,
            Kind::Drive => 2,
        };
        body.extend_from_slice(&[kind, c.can_eject as u8, t.len() as u8, d.len() as u8]);
        body.extend_from_slice(&(n.len() as u16).to_le_bytes());
        body.extend_from_slice(t.as_bytes());
        body.extend_from_slice(d.as_bytes());
        body.extend_from_slice(n.as_bytes());
    }
    let mut out = Vec::with_capacity(HEADER + body.len());
    header(&mut out, op, id, body.len());
    out.extend_from_slice(&body);
    out
}

/// The status of a reply, and its card when the status is 0; None for a
/// reply that does not parse.
pub fn read_reply(msg: &[u8]) -> Option<(u16, u32, Result<Card, i32>)> {
    let (op, id, body) = read_header(msg)?;
    let status = i32::from_le_bytes(body.get(..4)?.try_into().ok()?);
    if status != 0 {
        return Some((op, id, Err(status)));
    }
    let b = body.get(4..)?;
    let kind = match *b.first()? {
        0 => Kind::None,
        1 => Kind::NotOpenable,
        2 => Kind::Drive,
        _ => return None,
    };
    let (tl, dl) = (*b.get(2)? as usize, *b.get(3)? as usize);
    let nl = u16::from_le_bytes([*b.get(4)?, *b.get(5)?]) as usize;
    if tl > TITLE_MAX || dl > DETAIL_MAX || nl > NOTE_MAX || b.len() != 6 + tl + dl + nl {
        return None;
    }
    let text =
        |from: usize, len: usize| core::str::from_utf8(&b[from..from + len]).ok().map(String::from);
    let card = Card {
        kind,
        can_eject: *b.get(1)? != 0,
        title: text(6, tl)?,
        detail: text(6 + tl, dl)?,
        note: text(6 + tl + dl, nl)?,
    };
    Some((op, id, Ok(card)))
}

/// Answer `msg`. Eject acts on the stick; status only reads what the watch
/// holds, so a request never waits on the stick.
pub fn serve<S: Stick>(watch: &mut Watch, stick: &mut S, msg: &[u8]) -> Vec<u8> {
    let Some((op, id, body)) = read_header(msg) else { return reply(0, 0, EBADMSG, None) };
    if !body.is_empty() {
        return reply(op, id, EINVAL, None);
    }
    match op {
        OP_STATUS => {}
        OP_EJECT => {
            watch.eject(stick);
        }
        _ => return reply(op, id, EINVAL, None),
    }
    reply(op, id, 0, Some(&card(watch.shown())))
}
