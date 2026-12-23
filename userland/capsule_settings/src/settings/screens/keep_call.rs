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

//! Storing a change the compositor took in the policy store: a display's
//! arrangement or scale (keep.rs), or its accessibility (access/keep.rs).

use nonos_policy_proto::{Field, IPC_PAYLOAD_MAX, KIND_U8, OP_SET};

use crate::settings::ipc::call::call;

/// Whether `kept` is kept for the next start; true for a row that keeps
/// nothing.
pub fn store(port: u32, kept: Option<(Field, u8)>) -> bool {
    let Some((field, value)) = kept else { return true };
    let mut rx = [0u8; IPC_PAYLOAD_MAX];
    call(port, OP_SET, field as u32, KIND_U8, &[value], &mut rx).is_ok()
}
