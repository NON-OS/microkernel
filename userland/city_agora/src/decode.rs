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
//! Reading a frame back: the head, then the body of the kind read whole, or the
//! reason it is not a frame.

use alloc::string::String;

use crate::address::{Address, ADDRESS_LEN};
use crate::frame::{Body, Frame, FrameError, HEAD_LEN, MAGIC, MAX_FRAME, NAME_MAX, VERSION};

struct Take<'a>(&'a [u8]);

impl<'a> Take<'a> {
    fn bytes(&mut self, n: usize) -> Result<&'a [u8], FrameError> {
        if self.0.len() < n {
            return Err(FrameError::Short);
        }
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }

    fn id(&mut self) -> Result<[u8; 16], FrameError> {
        let mut id = [0u8; 16];
        id.copy_from_slice(self.bytes(16)?);
        Ok(id)
    }

    fn u64(&mut self) -> Result<u64, FrameError> {
        let mut w = [0u8; 8];
        w.copy_from_slice(self.bytes(8)?);
        Ok(u64::from_le_bytes(w))
    }

    fn address(&mut self) -> Result<Address, FrameError> {
        Address::from_bytes(self.bytes(ADDRESS_LEN)?).ok_or(FrameError::Short)
    }

    fn rest_text(&mut self) -> Result<String, FrameError> {
        let rest = core::mem::take(&mut self.0);
        String::from_utf8(rest.to_vec()).map_err(|_| FrameError::NotUtf8)
    }

    fn done(&self) -> Result<(), FrameError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(FrameError::TrailingBytes)
        }
    }
}

pub fn decode(bytes: &[u8]) -> Result<Frame, FrameError> {
    if bytes.len() > MAX_FRAME {
        return Err(FrameError::TooLong);
    }
    let mut t = Take(bytes);
    let head = t.bytes(HEAD_LEN)?;
    if head[..4] != MAGIC {
        return Err(FrameError::BadMagic);
    }
    // A reserved bit set is a later version: read as one, it would not
    // be the frame its sender wrote.
    if head[4] != VERSION || head[6..8] != [0, 0] {
        return Err(FrameError::BadVersion);
    }
    let request = u32::from_le_bytes([head[8], head[9], head[10], head[11]]);
    let body = match head[5] {
        1 => {
            let (from, log_id, records) = (t.address()?, t.id()?, t.u64()?);
            let name = t.rest_text()?;
            if name.len() > NAME_MAX {
                return Err(FrameError::TooLong);
            }
            Body::Hello { from, log_id, records, name }
        }
        2 => Body::VisitAsk { from: t.address()?, log_id: t.id()?, offset: t.u64()? },
        3 => {
            let (log_id, offset, total) = (t.id()?, t.u64()?, t.u64()?);
            Body::VisitPart { log_id, offset, total, data: core::mem::take(&mut t.0).to_vec() }
        }
        4 => Body::VisitRefused { log_id: t.id()? },
        5 => Body::Message { from: t.address()?, text: t.rest_text()? },
        6 => {
            let from = t.address()?;
            let record = core::mem::take(&mut t.0).to_vec();
            if record.is_empty() {
                return Err(FrameError::Short);
            }
            Body::Review { from, record }
        }
        _ => return Err(FrameError::UnknownKind),
    };
    t.done()?;
    Ok(Frame { request, body })
}
