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
//! Every way a log can fail to read or a record can fail to be written.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogError {
    /// Fewer bytes than the field or record needs.
    Truncated,
    /// The first four bytes are not `NEVL`.
    BadMagic,
    /// A version this reader does not speak.
    BadVersion,
    /// A header length other than those of the version.
    BadHeaderLen,
    /// Bytes left over after the last field of a body.
    TrailingBytes,
    /// A text field longer than MAX_TEXT, or a body longer than MAX_BODY.
    TextTooLong,
    BodyTooLong,
    NotUtf8,
    /// A record whose sequence number is not one past the last.
    SeqGap,
    /// A record whose time is before that of the last record.
    TimeBackwards,
    /// A seal whose hash is not the chain the reader computed.
    SealMismatch,
    /// A field holding a value its kind does not define.
    BadValue,
    /// A fork record anywhere but first, or a seal written by hand.
    Misplaced,
}

impl LogError {
    /// What went wrong, in words a person reads on screen or in a log.
    pub fn says(self) -> &'static str {
        match self {
            LogError::Truncated => "the bytes end before the record does",
            LogError::BadMagic => "not a NEVL log",
            LogError::BadVersion => "a NEVL version this reader does not speak",
            LogError::BadHeaderLen => "a header of the wrong length",
            LogError::TrailingBytes => "bytes left after a record's last field",
            LogError::TextTooLong => "a text past its limit",
            LogError::BodyTooLong => "a record body past its limit",
            LogError::NotUtf8 => "text that is not UTF-8",
            LogError::SeqGap => "a record out of sequence",
            LogError::TimeBackwards => "a record earlier than the one before it",
            LogError::SealMismatch => "a seal that does not match the chain",
            LogError::BadValue => "a field holding a value its kind does not define",
            LogError::Misplaced => "a fork or seal where it may not stand",
        }
    }
}
