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
//! Reading the answer to a one-round fetch request.

extern crate alloc;

use alloc::vec::Vec;

use crate::oid::ObjectId;
use crate::transport::TransportError;
use crate::wire::{read_pkt, Pkt};

/// What the server said before the pack, and the pack.
pub struct FetchReply<'a> {
    /// Commits the server cut the history at for this fetch.
    pub shallow: Vec<ObjectId>,
    /// Commits that were shallow here and whose parents this pack carries.
    pub unshallow: Vec<ObjectId>,
    /// The pack, from `PACK` to the end of the response.
    pub pack: &'a [u8],
}

/// Read a reply to `fetch_request`.
///
/// When the request carried shallow or deepen lines (`shallow_section`),
/// the reply opens with `shallow` and `unshallow` lines ended by a flush.
/// Then comes exactly one acknowledgement: `NAK`, or `ACK <id>` for the
/// first have the server knew. Then the pack. Anything else, including an
/// `ERR` line, is refused rather than skipped, so a reply this does not
/// understand never reaches the pack reader as if it were one.
pub fn read_fetch_reply(
    response: &[u8],
    shallow_section: bool,
) -> Result<FetchReply<'_>, TransportError> {
    let mut at = 0usize;
    let mut shallow = Vec::new();
    let mut unshallow = Vec::new();
    if shallow_section {
        loop {
            let (pkt, used) = next(response, at)?;
            at += used;
            match pkt {
                Pkt::Flush => break,
                Pkt::Data(line) => {
                    let line = line.strip_suffix(b"\n").unwrap_or(line);
                    if let Some(hex) = line.strip_prefix(b"shallow ") {
                        shallow.push(oid(hex)?);
                    } else if let Some(hex) = line.strip_prefix(b"unshallow ") {
                        unshallow.push(oid(hex)?);
                    } else {
                        return Err(refusal(line));
                    }
                }
            }
        }
    }
    let (pkt, used) = next(response, at)?;
    at += used;
    match pkt {
        Pkt::Data(line) => {
            let line = line.strip_suffix(b"\n").unwrap_or(line);
            if line != b"NAK" {
                let hex = line.strip_prefix(b"ACK ").ok_or_else(|| refusal(line))?;
                oid(hex)?;
            }
        }
        Pkt::Flush => return Err(TransportError::Malformed),
    }
    let pack = response.get(at..).ok_or(TransportError::Malformed)?;
    if !pack.starts_with(b"PACK") {
        return Err(TransportError::Malformed);
    }
    Ok(FetchReply { shallow, unshallow, pack })
}

fn next(response: &[u8], at: usize) -> Result<(Pkt<'_>, usize), TransportError> {
    let rest = response.get(at..).ok_or(TransportError::Malformed)?;
    read_pkt(rest).map_err(|_| TransportError::Malformed)
}

fn oid(hex: &[u8]) -> Result<ObjectId, TransportError> {
    let hex = core::str::from_utf8(hex).map_err(|_| TransportError::Malformed)?;
    if hex.len() != 40 {
        return Err(TransportError::Malformed);
    }
    ObjectId::from_hex(hex).ok_or(TransportError::Malformed)
}

/// An `ERR` line is the server refusing; anything else is a reply this does
/// not read.
fn refusal(line: &[u8]) -> TransportError {
    match line.starts_with(b"ERR ") {
        true => TransportError::Refused,
        false => TransportError::Malformed,
    }
}
