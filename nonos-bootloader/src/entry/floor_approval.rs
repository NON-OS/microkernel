// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

use nonos_boot::boot::crypto::floor_approval_file;
use nonos_boot::handoff::types::{Module, MODULE_KIND_FLOOR_APPROVAL};
use uefi::prelude::*;

pub fn floor_approval_module(st: &SystemTable<Boot>) -> Module {
    floor_approval_file(st).map_or(Module::default(), |b| Module {
        base: b.as_ptr() as u64,
        size: b.len() as u64,
        kind: MODULE_KIND_FLOOR_APPROVAL,
        reserved: 0,
    })
}
