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
//! A mixture of experts' shape from the metadata. DeepSeek-V3 and the
//! models built on it (`expert_gating_func` 2) score experts by a sigmoid
//! and may first keep the best `expert_group_used_count` of
//! `expert_group_count` equal groups; the others take a softmax over every
//! expert and no groups.

use super::arch::{Arch, Experts};
use super::config_read::optional;
use crate::gguf::{Gguf, GgufError};

const SOFTMAX: u32 = 1;
const SIGMOID: u32 = 2;

impl Experts {
    pub(super) fn read(g: &Gguf, arch: Arch) -> Result<Option<Experts>, GgufError> {
        if !matches!(arch, Arch::Qwen3Moe | Arch::DeepSeek2) {
            return Ok(None);
        }
        let u = |k: &[u8]| g.arch_key(k).and_then(|k| g.u32(&k)).map(|v| v as usize);
        let ou = |k: &[u8]| optional(g, k, |g, k| g.u32(k).map(|v| v as usize));
        let sigmoid = match optional(g, b"expert_gating_func", Gguf::u32)?.unwrap_or(SOFTMAX) {
            SOFTMAX => false,
            SIGMOID => true,
            _ => return Err(GgufError::Malformed),
        };
        let x = Experts {
            count: u(b"expert_count")?,
            used: u(b"expert_used_count")?,
            n_ff: u(b"expert_feed_forward_length")?,
            shared: ou(b"expert_shared_count")?.unwrap_or(0),
            norm: optional(g, b"expert_weights_norm", Gguf::bool)?
                .unwrap_or(arch == Arch::Qwen3Moe),
            scale: optional(g, b"expert_weights_scale", Gguf::f32)?.unwrap_or(1.0),
            sigmoid,
            groups: ou(b"expert_group_count")?.unwrap_or(1),
            groups_used: ou(b"expert_group_used_count")?.unwrap_or(1),
        };
        let per = x.count.checked_div(x.groups).unwrap_or(0);
        let grouped = x.groups > 1;
        if x.used == 0
            || x.used > x.count
            || per == 0
            || !x.count.is_multiple_of(x.groups)
            || (grouped && (x.groups_used == 0 || x.groups_used > x.groups))
            || (grouped && x.used > x.groups_used * per)
        {
            return Err(GgufError::Malformed);
        }
        Ok(Some(x))
    }
}
