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

//! What the floor rule held an image to, as the kernel is told it. Pure.

use crate::handoff::types::{HeldTo, ROLLBACK_STATE_DISK, ROLLBACK_STATE_TPM};
use crate::security::Floor;

pub fn held_to(floor: Floor) -> HeldTo {
    match floor {
        Floor::Held(floor) => HeldTo { floor, state: ROLLBACK_STATE_TPM },
        Floor::ShadowOnly(floor) => HeldTo { floor, state: ROLLBACK_STATE_DISK },
        Floor::Refuse | Floor::Unprotected => HeldTo::default(),
    }
}
