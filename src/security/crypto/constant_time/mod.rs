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

//! Constant-time primitives: selection, integer compare and bounded copy,
//! AES, and the result and self-check types.

pub mod aes;
pub mod core;
pub mod init;
pub mod ops;
pub mod types;

pub use self::core::{ct_select_u32, ct_select_u64, ct_select_u8};
pub use init::init;
pub use ops::{ct_copy_bounded, ct_gt_u32, ct_lt_u32, ct_lt_u64, ct_max_u32, ct_min_u32};
pub use types::{CtVerifyResult, SelfCheckResult, TimingMode};

pub mod aes_ct {
    pub use super::aes::*;
}
