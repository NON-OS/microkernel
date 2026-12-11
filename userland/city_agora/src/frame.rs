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
//! Agora frames, `NCTY` v1: one frame per mixnet payload, little-endian.
//!
//!   magic "NCTY" | version u8 = 1 | kind u8 | reserved u16 = 0 | request u32
//!
//! then the body of the kind. A frame a peer must answer carries the sender
//! address, which is the only way back: there is no account to look up.

use alloc::vec::Vec;

use crate::address::{Address, ADDRESS_LEN};

pub const MAGIC: [u8; 4] = *b"NCTY";
pub const VERSION: u8 = 1;
pub const HEAD_LEN: usize = 12;
/// The most one net.nym SEND carries (capsule_net_nym MIX_PAYLOAD_MAX).
pub const MAX_FRAME: usize = 1024;
/// A visit part bytes, and the text of a message, at most.
pub const PART_MAX: usize = MAX_FRAME - HEAD_LEN - 16 - 16;
pub const TEXT_MAX: usize = MAX_FRAME - HEAD_LEN - ADDRESS_LEN;
pub const NAME_MAX: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// A city saying it is here: which log it keeps and how long it is.
    Hello {
        from: Address,
        log_id: [u8; 16],
        records: u64,
        name: Vec<u8>,
    },
    /// Asking to see the log of a city from `offset` on.
    VisitAsk {
        from: Address,
        log_id: [u8; 16],
        offset: u64,
    },
    /// `data` is the bytes of the log from `offset`; the log is `total` long.
    VisitPart {
        log_id: [u8; 16],
        offset: u64,
        total: u64,
        data: Vec<u8>,
    },
    /// The city keeps its log to itself.
    VisitRefused {
        log_id: [u8; 16],
    },
    Message {
        from: Address,
        text: Vec<u8>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub request: u32,
    pub body: Body,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    Short,
    BadMagic,
    BadVersion,
    UnknownKind,
    TooLong,
    TrailingBytes,
    NotUtf8,
}

impl Body {
    fn kind(&self) -> u8 {
        match self {
            Body::Hello { .. } => 1,
            Body::VisitAsk { .. } => 2,
            Body::VisitPart { .. } => 3,
            Body::VisitRefused { .. } => 4,
            Body::Message { .. } => 5,
        }
    }
}

impl Frame {
    /// The frame bytes, or TooLong if they would not fit one payload.
    pub fn encode(&self) -> Result<Vec<u8>, FrameError> {
        let mut out = Vec::with_capacity(MAX_FRAME);
        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&[VERSION, self.body.kind(), 0, 0]);
        out.extend_from_slice(&self.request.to_le_bytes());
        match &self.body {
            Body::Hello { from, log_id, records, name } => {
                if name.len() > NAME_MAX || core::str::from_utf8(name).is_err() {
                    return Err(FrameError::TooLong);
                }
                out.extend_from_slice(&from.bytes());
                out.extend_from_slice(log_id);
                out.extend_from_slice(&records.to_le_bytes());
                out.extend_from_slice(name);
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
                if core::str::from_utf8(text).is_err() {
                    return Err(FrameError::NotUtf8);
                }
                out.extend_from_slice(&from.bytes());
                out.extend_from_slice(text);
            }
        }
        if out.len() > MAX_FRAME {
            return Err(FrameError::TooLong);
        }
        Ok(out)
    }
}
