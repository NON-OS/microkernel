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
//! The hot loops, once per CPU class. Every class computes the same bits:
//! the integer block sums of a quantized dot product are exact whichever
//! instructions form them, and the float steps that follow are the same
//! scalar code in the same order (`fold`). So a deterministic session may
//! run on any class, and its receipt names the one it ran on.

#[cfg(target_arch = "aarch64")]
mod arm;
#[cfg(target_arch = "aarch64")]
mod arm_dot;
#[cfg(target_arch = "aarch64")]
mod arm_float;
#[cfg(target_arch = "aarch64")]
mod arm_neon;
#[cfg(target_arch = "aarch64")]
mod arm_sme;
#[cfg(target_arch = "aarch64")]
mod arm_sme_k;
#[cfg(target_arch = "aarch64")]
mod arm_sme_rows;
#[cfg(target_arch = "aarch64")]
mod arm_sme_table;
#[cfg(target_arch = "aarch64")]
mod arm_table;
#[cfg(target_arch = "aarch64")]
mod arm_table_k;
mod batch;
mod class;
#[cfg(target_arch = "aarch64")]
mod class_arm;
#[cfg(target_arch = "x86_64")]
mod class_x86;
mod declared;
mod fold;
mod gate;
pub(crate) mod plain;
pub(crate) mod plain_low;
mod scalar;
mod set;
mod tiles;
#[cfg(target_arch = "x86_64")]
mod x86;
#[cfg(target_arch = "x86_64")]
mod x86_amx;
#[cfg(target_arch = "x86_64")]
mod x86_amx_k;
#[cfg(target_arch = "x86_64")]
mod x86_amx_kfold;
#[cfg(target_arch = "x86_64")]
mod x86_amx_pair;
#[cfg(target_arch = "x86_64")]
mod x86_amx_q6;
#[cfg(target_arch = "x86_64")]
mod x86_amx_rows;
#[cfg(target_arch = "x86_64")]
mod x86_amx_split;
#[cfg(target_arch = "x86_64")]
mod x86_amx_tile;
#[cfg(target_arch = "x86_64")]
mod x86_avx2;
#[cfg(target_arch = "x86_64")]
mod x86_avx2_batch;
#[cfg(target_arch = "x86_64")]
mod x86_avx2_blocks;
#[cfg(target_arch = "x86_64")]
mod x86_avx512;
#[cfg(target_arch = "x86_64")]
mod x86_gate;
#[cfg(target_arch = "x86_64")]
mod x86_q5;
#[cfg(target_arch = "x86_64")]
mod x86_split_block;
#[cfg(target_arch = "x86_64")]
mod x86_vnni;
#[cfg(target_arch = "x86_64")]
mod x86_vnni_k;
#[cfg(target_arch = "x86_64")]
mod x86_vnni_k4;
#[cfg(target_arch = "x86_64")]
mod x86_vnni_k4_sums;
#[cfg(target_arch = "x86_64")]
mod x86_vnni_q6;
#[cfg(target_arch = "x86_64")]
mod x86_vnni_tile;
#[cfg(target_arch = "x86_64")]
mod x86_wide;
#[cfg(target_arch = "x86_64")]
mod x86_wide_k;
#[cfg(target_arch = "x86_64")]
mod x86_wide_q6;
#[cfg(target_arch = "x86_64")]
mod x86_wide_spread;

pub use batch::{ActRow, BatchKind};

/// The arithmetic every class shares: the scalar fold and the order it
/// adds block terms in, the quantizers, and every other step a token
/// value depends on. Any change to the bits any class gives any input
/// takes a new number, so an inference record re-runs only on an engine
/// whose arithmetic is the one that wrote it.
pub const KERNEL_SET: u32 = 1;
pub use class::{available, best, kernels};
pub use declared::declare;
pub use scalar::SCALAR;
pub use set::Kernels;
pub use tiles::{pack, row_values, tile_from, TILE_ROWS};
