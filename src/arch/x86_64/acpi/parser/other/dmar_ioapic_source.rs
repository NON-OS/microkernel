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

//! The requester of an IO-APIC scope id. Pure; kernel_proofs::dmar_scope.

use super::dmar_ioapic::IoapicScope;
use super::dmar_scope::MAX_PATH;

/// The secondary bus behind the bridge at `bus`/`device`/`function`, None
/// when it cannot be read. A trait, not a closure, so `source_id` stays
/// inside what the extraction translates.
pub trait Secondary {
    fn secondary(&self, bus: u8, device: u8, function: u8) -> Option<u8>;
}

/// The requester id: the last hop device and function on the bus the path
/// reaches, each bridge before it read for its secondary bus by `bridges`
/// (VT-d 8.3.1).
pub fn source_id<S: Secondary>(s: &IoapicScope, bridges: &S) -> Option<u16> {
    let n = s.path_len as usize;
    if n == 0 || n > MAX_PATH {
        return None;
    }
    let mut i = 0;
    let mut valid = true;
    while i < n {
        let (d, f) = s.path[i];
        valid = valid && d <= 31 && f <= 7;
        i += 1;
    }
    if !valid {
        return None;
    }
    let mut bus = Some(s.start_bus);
    let mut i = 0;
    while i + 1 < n {
        let (d, f) = s.path[i];
        bus = match bus {
            Some(b) => bridges.secondary(b, d, f),
            None => None,
        };
        i += 1;
    }
    let bus = bus?;
    let (d, f) = s.path[n - 1];
    Some((bus as u16) << 8 | (d as u16) << 3 | f as u16)
}
