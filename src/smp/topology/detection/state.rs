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

//! The secondaries the probe found, for bring-up to start. Nothing else the
//! probe learns is kept: no NUMA node or cache-sharing record exists, so no
//! query can answer from an empty one.

extern crate alloc;

use alloc::vec::Vec;
use spin::Mutex;

static AP_LIST: Mutex<Vec<u32>> = Mutex::new(Vec::new());

pub(super) fn set_ap_list(ids: Vec<u32>) {
    *AP_LIST.lock() = ids;
}

/// Every secondary the platform reported, named as the interrupt controller
/// names it.
pub fn get_ap_list() -> Vec<u32> {
    AP_LIST.lock().clone()
}
