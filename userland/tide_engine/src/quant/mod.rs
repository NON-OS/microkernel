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
//! The weight formats of the pinned models and the activation formats their
//! dot products take. Every dot product sums its integer products exactly
//! and then adds one float per block in block order, so any kernel that
//! gets the integers right, scalar or SIMD, gets the same bits.

mod act;
mod dot;
mod f16;
pub(crate) mod iq4_nl;
pub(crate) mod q2_k;
pub(crate) mod q3_k;
pub(crate) mod q4_0;
pub(crate) mod q4_k;
#[cfg(test)]
mod q4_k_tests;
pub(crate) mod q5_0;
pub(crate) mod q5_1;
pub(crate) mod q5_k;
pub(crate) mod q6_k;
pub(crate) mod q8_0;
pub(crate) mod q8_k;
mod ty;

pub use act::Act;
pub use dot::dequantize_row;
pub use f16::{f16_to_f32, f32_to_f16};
pub use ty::GgmlType;
