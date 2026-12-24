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

//! What the interfaces said of themselves, kept for a reader that comes after
//! another (hid_relay.rs): the descriptor and the feature report of each, the
//! latest alone. MTP says them once, and without them no report can be read.

extern crate alloc;
use alloc::vec::Vec;

use super::hid_record::{HDR, KIND_REPORT};

/// Bytes kept at most, headers included: half of the channel, so they fit it
/// with room for reports. A keyboard describes itself in a few hundred.
pub(super) const KEPT_MAX: usize = super::hid_relay::CAPACITY / 2;

pub(super) struct Record {
    pub kind: u8,
    pub iface: u8,
    pub bytes: Vec<u8>,
}

#[derive(Default)]
pub(super) struct Said(Vec<Record>);

impl Said {
    /// Keep a record that is no report, in the place of the one before it.
    /// One there is no room or no memory for is not kept.
    pub fn keep(&mut self, kind: u8, iface: u8, bytes: &[u8]) {
        if kind == KIND_REPORT {
            return;
        }
        self.0.retain(|r| (r.kind, r.iface) != (kind, iface));
        let held: usize = self.0.iter().map(|r| HDR + r.bytes.len()).sum();
        let mut copy = Vec::new();
        let room = held + HDR + bytes.len() <= KEPT_MAX
            && copy.try_reserve_exact(bytes.len()).is_ok()
            && self.0.try_reserve(1).is_ok();
        if room {
            copy.extend_from_slice(bytes);
            self.0.push(Record { kind, iface, bytes: copy });
        }
    }

    pub fn records(&self) -> &[Record] {
        &self.0
    }
}
