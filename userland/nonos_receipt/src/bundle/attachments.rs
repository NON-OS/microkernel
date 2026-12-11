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
//! The attachments of a bundle, framed: each `kind u16 | reserved u16 = 0 |
//! len u32` and its bytes, in any order, a once-only kind at most once.

use alloc::vec::Vec;

use super::kind::Kind;
use crate::consts::ATTACHMENT_HEAD_LEN;
use crate::error::{Error, Place};
use crate::read::Reader;

/// One attachment as its kind and bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Raw<'a> {
    pub kind: Kind,
    pub body: &'a [u8],
}

fn one<'a>(r: &mut Reader<'a>) -> Result<Raw<'a>, Error> {
    let head = r.take(ATTACHMENT_HEAD_LEN, "attachment_head")?;
    let mut h = Reader::new(head, Place::Attachments);
    let n = h.u16("kind")?;
    let kind = Kind::of(n).ok_or(Error::AttachmentKind(n))?;
    if h.u16("reserved")? != 0 {
        return Err(Error::Reserved(Place::Attachment(n)));
    }
    let len = usize::try_from(h.u32("len")?)
        .map_err(|_| Error::CutShort { at: Place::Attachment(n), field: "body" })?;
    let body = r
        .take(len, "body")
        .map_err(|_| Error::CutShort { at: Place::Attachment(n), field: "body" })?;
    Ok(Raw { kind, body })
}

/// Every attachment in `bytes`, refusing an unknown kind, a reserved field
/// that is not zero, a short body and a once-only kind given twice.
pub fn split_attachments(bytes: &[u8]) -> Result<Vec<Raw<'_>>, Error> {
    let mut r = Reader::new(bytes, Place::Attachments);
    let mut out: Vec<Raw<'_>> = Vec::new();
    while !r.done() {
        let a = one(&mut r)?;
        if a.kind.once() && out.iter().any(|b| b.kind == a.kind) {
            return Err(Error::AttachmentRepeated(a.kind.number()));
        }
        out.push(a);
    }
    Ok(out)
}

/// The head of an attachment of `len` bytes.
pub fn attachment_head(kind: Kind, len: usize) -> Result<[u8; ATTACHMENT_HEAD_LEN], Error> {
    let at = Place::Attachment(kind.number());
    let len = u32::try_from(len).map_err(|_| Error::TooLong { at, field: "body" })?;
    let mut out = [0u8; ATTACHMENT_HEAD_LEN];
    out[..2].copy_from_slice(&kind.number().to_le_bytes());
    out[4..].copy_from_slice(&len.to_le_bytes());
    Ok(out)
}
