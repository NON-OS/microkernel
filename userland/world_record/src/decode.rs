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

//! The bytes of a record to a Record, within every bound, and where its signed
//! part ends. Nothing here checks a signature; verify.rs does.

use alloc::string::String;

use crate::error::Error;
use crate::layout::*;
use crate::listing_id::app_id_ok;
use crate::record::{Body, Publisher, Record};
use crate::wire::Cursor;

/// The record, and the length of its signed part (all but the signatures).
pub fn decode(bytes: &[u8]) -> Result<(Record, usize), Error> {
    if bytes.len() > RECORD_MAX {
        return Err(Error::Length);
    }
    let mut c = Cursor::new(bytes);
    if c.array::<4>()? != MAGIC {
        return Err(Error::Shape);
    }
    let kind = c.u8()?;
    if c.u8()? != VERSION || c.array::<2>()? != [0, 0] {
        return Err(Error::Shape);
    }
    let publisher = Publisher { ed25519: c.array()?, mldsa65: c.array()? };
    let (seq, expiry_ms) = (c.u64()?, c.u64()?);
    let body_len = c.u32()? as usize;
    let signed = HEAD.checked_add(body_len).ok_or(Error::Length)?;
    if signed.checked_add(SIGS) != Some(bytes.len()) {
        return Err(Error::Length);
    }
    let mut b = Cursor::new(c.take(body_len)?);
    let body = match kind {
        1 => Body::Hello { machine_id: b.array()?, nym: b.array()? },
        2 => Body::Listing {
            machine_id: b.array()?,
            listing_id: b.array()?,
            app_id: app_id(&mut b)?,
            release: b.sized(RECORD_MAX)?,
            receipt: b.sized(RECORD_MAX)?,
            shape: b.sized(SHAPE_MAX)?,
        },
        3 => Body::Tombstone { listing_id: b.array()?, app_id: app_id(&mut b)? },
        _ => return Err(Error::Shape),
    };
    if !b.done() {
        return Err(Error::Length);
    }
    Ok((Record { publisher, seq, expiry_ms, body }, signed))
}

fn app_id(c: &mut Cursor) -> Result<String, Error> {
    let raw = c.sized(APP_ID_MAX)?;
    let id = String::from_utf8(raw).map_err(|_| Error::Bounds)?;
    if !app_id_ok(&id) {
        return Err(Error::Bounds);
    }
    Ok(id)
}
