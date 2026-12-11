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
//! Writing a frame: the head, then the body of the kind, refused before it is
//! sent if it would not fit one mixnet payload.

use alloc::vec::Vec;

use crate::frame::{Body, Frame, FrameError, MAGIC, MAX_FRAME, NAME_MAX, VERSION};

impl Frame {
    /// The frame bytes, or TooLong if they would not fit one payload.
    pub fn encode(&self) -> Result<Vec<u8>, FrameError> {
        let mut out = Vec::with_capacity(MAX_FRAME);
        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&[VERSION, self.body.kind(), 0, 0]);
        out.extend_from_slice(&self.request.to_le_bytes());
        match &self.body {
            Body::Hello { from, log_id, records, name } => {
                if name.len() > NAME_MAX {
                    return Err(FrameError::TooLong);
                }
                out.extend_from_slice(&from.bytes());
                out.extend_from_slice(log_id);
                out.extend_from_slice(&records.to_le_bytes());
                out.extend_from_slice(name.as_bytes());
            }
            Body::VisitAsk { from, log_id, offset } => {
                out.extend_from_slice(&from.bytes());
                out.extend_from_slice(log_id);
                out.extend_from_slice(&offset.to_le_bytes());
            }
            Body::VisitPart { log_id, offset, total, data } => {
                out.extend_from_slice(log_id);
                out.extend_from_slice(&offset.to_le_bytes());
                out.extend_from_slice(&total.to_le_bytes());
                out.extend_from_slice(data);
            }
            Body::VisitRefused { log_id } => out.extend_from_slice(log_id),
            Body::Message { from, text } => {
                out.extend_from_slice(&from.bytes());
                out.extend_from_slice(text.as_bytes());
            }
            Body::Review { from, record } => {
                out.extend_from_slice(&from.bytes());
                out.extend_from_slice(record);
            }
        }
        if out.len() > MAX_FRAME {
            return Err(FrameError::TooLong);
        }
        Ok(out)
    }
}
