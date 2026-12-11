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

//! `FpSimdSlot`: a task saved FP and SIMD context, its valid, enabled and
//! dirty flags, and its SME slot.

use super::context::FpSimdContext;
use super::sme_slot::SmeSlot;

#[repr(C)]
pub struct FpSimdSlot {
    pub ctx: FpSimdContext,
    pub valid: bool,
    pub enabled: bool,
    pub dirty: bool,
    pub sme: SmeSlot,
}

impl FpSimdSlot {
    pub const fn zeroed() -> Self {
        Self {
            ctx: FpSimdContext::zeroed(),
            valid: false,
            enabled: false,
            dirty: false,
            sme: SmeSlot::zeroed(),
        }
    }
}
