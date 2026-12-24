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

//! `IpcMessage`: sender, receiver, payload, timestamp, correlation id and
//! workbench stamp, with a checksum computed at construction and checked
//! by `validate_integrity`; payloads over `MAX_MESSAGE_SIZE` are refused.

extern crate alloc;

use alloc::{string::String, vec::Vec};

use super::hash::{compute_checksum, verify_checksum};
use super::limits::MAX_MESSAGE_SIZE;

#[derive(Debug, Clone)]
pub struct IpcMessage {
    pub from: String,
    pub to: String,
    pub data: Vec<u8>,
    pub timestamp_ms: u64,
    pub correlation: u64,
    /// The sending developer workbench and its generation when the message
    /// was queued, or None outside every workbench. A message whose
    /// workbench has since moved on (revoked or paused) is dropped at receive
    /// (`security::workbench::gate::current`).
    pub stamp: Option<(u64, u64)>,
    checksum64: u64,
}

/// A copy of `name` for a message, or an error when the heap cannot spare
/// it: a message is built at low memory too, and an allocation that cannot
/// fail ends in the OOM path, which powers the machine off.
fn try_name(name: &str) -> Result<String, &'static str> {
    let mut s = String::new();
    s.try_reserve_exact(name.len()).map_err(|_| "No memory for the message names")?;
    s.push_str(name);
    Ok(s)
}

impl IpcMessage {
    pub fn new(from: &str, to: &str, data: &[u8]) -> Result<Self, &'static str> {
        if data.len() > MAX_MESSAGE_SIZE {
            return Err("Message payload too large");
        }

        let ts = crate::time::timestamp_millis();
        let csum = compute_checksum(from, to, data, ts)?;

        Ok(Self {
            from: try_name(from)?,
            to: try_name(to)?,
            data: super::wipe::try_copy(data)?,
            timestamp_ms: ts,
            correlation: 0,
            stamp: None,
            checksum64: csum,
        })
    }

    pub fn with_timestamp(
        from: &str,
        to: &str,
        data: &[u8],
        ts: u64,
    ) -> Result<Self, &'static str> {
        let csum = compute_checksum(from, to, data, ts)?;
        Ok(Self {
            from: try_name(from)?,
            to: try_name(to)?,
            data: super::wipe::try_copy(data)?,
            timestamp_ms: ts,
            correlation: 0,
            stamp: None,
            checksum64: csum,
        })
    }

    #[inline]
    pub fn validate_integrity(&self) -> bool {
        verify_checksum(&self.from, &self.to, &self.data, self.timestamp_ms, self.checksum64)
    }
}
