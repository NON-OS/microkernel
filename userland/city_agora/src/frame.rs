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

use alloc::string::String;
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
/// The longest review one frame carries.
pub const RECORD_MAX: usize = MAX_FRAME - HEAD_LEN - ADDRESS_LEN;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// A city saying it is here: which log it keeps and how long it is.
    Hello {
        from: Address,
        log_id: [u8; 16],
        records: u64,
        name: String,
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
        text: String,
    },
    /// An NRV1 review written on the sending machine, carried as it was
    /// signed; the market of the receiver checks it whole.
    Review {
        from: Address,
        record: Vec<u8>,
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

impl FrameError {
    /// What was wrong with the frame, in words for the Agora panel.
    pub fn says(self) -> &'static str {
        match self {
            FrameError::Short => "a message that came cut short",
            FrameError::BadMagic => "a message not from an Agora",
            FrameError::BadVersion => "an Agora version this City does not speak",
            FrameError::UnknownKind => "a kind of message this City does not know",
            FrameError::TooLong => "a message longer than the Agora allows",
            FrameError::TrailingBytes => "a message with more after its end",
            FrameError::NotUtf8 => "a message whose text could not be read",
        }
    }
}

impl Body {
    pub(crate) fn kind(&self) -> u8 {
        match self {
            Body::Hello { .. } => 1,
            Body::VisitAsk { .. } => 2,
            Body::VisitPart { .. } => 3,
            Body::VisitRefused { .. } => 4,
            Body::Message { .. } => 5,
            Body::Review { .. } => 6,
        }
    }
}
