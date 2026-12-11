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
//! The forward pass, a layer at a time over a batch of rows. A row is one
//! token of one session; the batch of a wave holds rows of many sessions, and a
//! prefill holds many positions of one. Every row is computed as it would
//! be alone, so a token never depends on what else shared its wave.

mod attention;
mod attention_rows;
mod choose;
mod ctx;
mod layer;
mod logits;
mod matmul;
mod matmul_acts;
mod mla;
mod mla_absorb;
mod moe;
mod moe_one;
mod norm;
mod prepared;
mod rope;
mod swiglu;
mod wave;

pub use ctx::Ctx;
pub use layer::{apply_layer, attention_block, ffn_input};
pub use logits::{logits, normed};
pub use matmul::{matmul, multiply};
pub use mla::query;
pub use moe::{add_shared, apply_experts, route, Routes};
pub use norm::rms_norm;
pub use prepared::{prepare, Prepared};
pub use rope::Turn;
pub use swiglu::swiglu;
pub use wave::{embed, forward, forward_between, forward_span, Row};
