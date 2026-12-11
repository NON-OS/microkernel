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
//! The header decoder of the NEVL log, compiled from userland/nonos_eventlog
//! source for extraction: the exact files the city reads logs with.

#![no_std]
extern crate alloc;

#[path = "../../../../userland/nonos_eventlog/src/bytes.rs"]
pub mod bytes;
#[path = "../../../../userland/nonos_eventlog/src/error.rs"]
pub mod error;
#[path = "../../../../userland/nonos_eventlog/src/header.rs"]
pub mod header;
#[path = "../../../../userland/nonos_eventlog/src/limits.rs"]
pub mod limits;
#[path = "../../../../userland/nonos_eventlog/src/record.rs"]
pub mod record;

/// The receipt body, at the path it has in the event log crate.
pub mod body;

pub use limits::{MAX_BODY, MAX_TEXT};

pub fn record_head_decode(input: &[u8]) -> Result<record::RecordHead, error::LogError> {
    record::RecordHead::decode(input)
}

pub fn record_head_to_bytes(head: &record::RecordHead) -> [u8; 24] {
    head.to_bytes()
}

pub fn receipt_encode(r: &body::receipt::Receipt, out: &mut alloc::vec::Vec<u8>) {
    r.encode(out)
}

pub fn receipt_decode(
    c: &mut bytes::Cursor<'_>,
) -> Result<body::receipt::Receipt, error::LogError> {
    body::receipt::Receipt::decode(c)
}

pub fn header_decode(input: &[u8]) -> Result<header::LogHeader, error::LogError> {
    header::LogHeader::decode(input)
}
