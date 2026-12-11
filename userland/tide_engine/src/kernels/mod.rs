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

/// Declares each module for one target architecture.
macro_rules! arch_mods {
    ($arch:literal; $($m:ident),* $(,)?) => { $( #[cfg(target_arch = $arch)] mod $m; )* };
}

arch_mods!("aarch64";
    arm,
    arm_dot,
    arm_float,
    arm_neon,
    arm_sme,
    arm_sme_k,
    arm_sme_rows,
    arm_sme_table,
    arm_table,
    arm_table_k,
    class_arm
);
arch_mods!("x86_64";
    class_x86,
    x86,
    x86_attend,
    x86_attend_many,
    x86_attend_pair,
    x86_attend_sum,
    x86_attend_two,
    x86_attend_wide,
    x86_exp,
    x86_f16,
    x86_amx,
    x86_amx_acts,
    x86_amx_k,
    x86_amx_kfold,
    x86_amx_pair,
    x86_amx_q6,
    x86_amx_rows,
    x86_amx_split,
    x86_amx_tile,
    x86_avx2,
    x86_avx2_batch,
    x86_avx2_batch_k4,
    x86_avx2_out,
    x86_avx2_tile,
    x86_avx2_tile_pack,
    x86_avx2_tile_q6,
    x86_avx2_tile_q6_pack,
    x86_avx2_tile_sums,
    x86_avx2_blocks,
    x86_avx512,
    x86_avx512_tile,
    x86_avx512_tile_pack,
    x86_avx512_tile_q6,
    x86_avx512_tile_sums,
    x86_gate,
    x86_q5,
    x86_split_block,
    x86_vnni,
    x86_vnni_k,
    x86_out,
    x86_q8k,
    x86_vnni_k4,
    x86_vnni_k4_narrow,
    x86_vnni_k4_sums,
    x86_vnni_q6,
    x86_vnni_q6_sums,
    x86_wide,
    x86_wide_k,
    x86_wide_q6,
    x86_wide_spread
);
pub mod attend;
mod batch;
mod by_act;
mod cache;
mod class;
mod declared;
pub mod exp;
mod fold;
pub mod fused;
mod gate;
pub(crate) mod plain;
pub(crate) mod plain_low;
pub mod quantize;
mod scalar;
mod set;
mod set_rows;
mod tiles;
mod tiles_sums;

pub use batch::{ActRow, BatchKind};
pub use by_act::ByAct;
pub use cache::{declare_l2, described, l2_bytes};

/// The arithmetic every class shares: the scalar fold and the order it
/// adds block terms in, the quantizers, and every other step a token
/// value depends on. Any change to the bits any class gives any input
/// takes a new number, so an inference record re-runs only on an engine
/// whose arithmetic is the one that wrote it.
pub const KERNEL_SET: u32 = 2;
pub use class::{available, best, kernels};
pub use declared::{declare, prefer_narrow};
pub use scalar::SCALAR;
pub use set::Kernels;
pub use tiles::{pack, row_values, tile_from, TILE_ROWS};
