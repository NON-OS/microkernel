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

//! Link 7 filled and emptied (ADR 0003). The bytes of the header and links
//! 1 to 6 are kept exactly, so the head L6 a publish document was made for
//! is the head of the receipt it is put in; only link 7 is written again.

use alloc::vec::Vec;

use crate::error::Error;
use crate::frame::{link_head, split};
use crate::link::Link;

/// The longest publish document: magic, version, four values, then the
/// signed structure, the signature and the point, each at its cap.
pub const MAX_PUBLISH_DOC: usize = 1312;

/// `receipt` with `document` as its link 7. A bundle, with attachments
/// after link 7, is refused, as is a document over MAX_PUBLISH_DOC.
pub fn quoted(receipt: &[u8], document: &[u8]) -> Result<Vec<u8>, Error> {
    if document.len() > MAX_PUBLISH_DOC {
        return Err(Error::BodyTooLong(Link::Quote));
    }
    let frame = split(receipt)?;
    if !frame.rest.is_empty() {
        return Err(Error::Trailing);
    }
    let last = frame.links.last().ok_or(Error::LinkCount(0))?;
    let at = last.head.as_ptr() as usize - receipt.as_ptr() as usize;
    let mut out = receipt[..at].to_vec();
    out.extend_from_slice(&link_head(Link::Quote, document.len())?);
    out.extend_from_slice(document);
    Ok(out)
}

/// `receipt` with link 7 empty again: the receipt of the build.
pub fn emptied(receipt: &[u8]) -> Result<Vec<u8>, Error> {
    quoted(receipt, &[])
}
