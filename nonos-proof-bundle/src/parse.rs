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

//! The strict parse: one shape, one digest, nothing after it.

use crate::frame::{entry, order, u16_at};
use crate::{Kind, Refusal, DIGEST_BYTES, FLAGS_AT, HEAD, MAGIC, MAX_BYTES, MAX_ENTRIES};
use crate::{NONCE_AT, VERSION, VERSION_AT};
use sha2::{Digest, Sha256};

/// One entry: its kind and its bytes, borrowed from the file.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry<'a> {
    pub kind: Kind,
    pub bytes: &'a [u8],
}

/// A bundle whose frame, order and digest all hold.
#[derive(Clone, Copy, Debug)]
pub struct Bundle<'a> {
    pub nonce: [u8; 32],
    /// The sha256 the file ends with.
    pub digest: [u8; DIGEST_BYTES],
    count: usize,
    body: &'a [u8],
}

impl<'a> Bundle<'a> {
    pub fn len(&self) -> usize {
        self.count
    }

    /// Never true: a bundle holds its device statement.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn entries(&self) -> Entries<'a> {
        Entries { rest: self.body }
    }
}

/// The entries in file order.
pub struct Entries<'a> {
    rest: &'a [u8],
}

impl<'a> Iterator for Entries<'a> {
    type Item = Entry<'a>;

    fn next(&mut self) -> Option<Entry<'a>> {
        let (e, rest) = entry(self.rest).ok()?;
        self.rest = rest;
        Some(e)
    }
}

pub fn parse(b: &[u8]) -> Result<Bundle<'_>, Refusal> {
    if b.len() < HEAD + DIGEST_BYTES || b.len() > MAX_BYTES {
        return Err(Refusal::Size);
    }
    if &b[..MAGIC.len()] != MAGIC || u16_at(b, VERSION_AT) != Some(VERSION) {
        return Err(Refusal::Magic);
    }
    if u16_at(b, FLAGS_AT) != Some(0) {
        return Err(Refusal::Flags);
    }
    let count = usize::from(u16_at(b, HEAD - 2).unwrap_or(0));
    if count == 0 || count > MAX_ENTRIES {
        return Err(Refusal::Count);
    }
    let (signed, tail) = b.split_at(b.len() - DIGEST_BYTES);
    let body = &signed[HEAD..];
    let mut rest = body;
    let mut kinds = [Kind::Device; MAX_ENTRIES];
    for k in kinds.iter_mut().take(count) {
        let (e, r) = entry(rest)?;
        *k = e.kind;
        rest = r;
    }
    if !rest.is_empty() {
        return Err(Refusal::Trailing);
    }
    order(kinds[..count].iter().copied())?;
    let digest: [u8; DIGEST_BYTES] = Sha256::digest(signed).into();
    if digest[..] != tail[..] {
        return Err(Refusal::Digest);
    }
    let nonce = b[NONCE_AT..HEAD - 2].try_into().map_err(|_| Refusal::Size)?;
    Ok(Bundle { nonce, digest, count, body })
}
