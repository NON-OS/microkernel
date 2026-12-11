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
//! YaRN, a rotary embedding stretched past the context it was trained on:
//! the angle of each pair mixed between the stretched angle and the original by
//! a ramp over the pairs, its cos and sin scaled, and the attention scaled
//! to match, as llama.cpp computes them from a file `rope.scaling` keys.

use super::config_read::optional;
use super::Arch;
use crate::gguf::{Gguf, GgufError};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Yarn {
    /// The stretch: 1 / `rope.scaling.factor`.
    pub freq_scale: f32,
    /// The ramp runs from pair `corr[0]` (original angles) to `corr[1]`.
    pub corr: [f32; 2],
    /// Applied to every cos and sin.
    pub mscale: f32,
    /// The scale of the attention, in place of 1 / sqrt(head width).
    pub attn_scale: f32,
}

fn mscale(scale: f32, m: f32) -> f32 {
    if scale <= 1.0 {
        1.0
    } else {
        0.1 * m * libm::logf(scale) + 1.0
    }
}

fn corr_dim(dims: usize, n_ctx_orig: f32, beta: f32, base: f32) -> f32 {
    dims as f32 * libm::logf(n_ctx_orig / (beta * 2.0 * core::f32::consts::PI))
        / (2.0 * libm::logf(base))
}

/// The YaRN of the file, if its rotary is stretched that way. `dims` are the
/// rotated dimensions of a head, `head_dim` its width in Q and K. A YaRN
/// file without a positive factor or its original context is malformed,
/// and so is any of these keys present as another type.
pub fn read(
    g: &Gguf,
    arch: Arch,
    dims: usize,
    head_dim: usize,
    base: f32,
) -> Result<Option<Yarn>, GgufError> {
    if optional(g, b"rope.scaling.type", |g, k| g.str(k).map(<[u8]>::to_vec))?.as_deref()
        != Some(b"yarn")
    {
        return Ok(None);
    }
    let f = |k: &[u8]| optional(g, k, Gguf::f32);
    let factor = f(b"rope.scaling.factor")?.filter(|f| *f > 0.0).ok_or(GgufError::Malformed)?;
    let n_ctx_orig = optional(g, b"rope.scaling.original_context_length", Gguf::u32)?
        .ok_or(GgufError::Malformed)? as f32;
    // the betas of llama.cpp when the file gives none.
    let (fast, slow) = (
        f(b"rope.scaling.yarn_beta_fast")?.unwrap_or(32.0),
        f(b"rope.scaling.yarn_beta_slow")?.unwrap_or(1.0),
    );
    let freq_scale = 1.0 / factor;
    let stretch = 1.0 / freq_scale;
    // The files of DeepSeek-V2 store its log multiplier times 0.1.
    let log_mul = f(b"rope.scaling.yarn_log_multiplier")?.map_or(0.0, |m| {
        if arch == Arch::DeepSeek2 {
            m / 0.1
        } else {
            m
        }
    });
    let mut attn_factor = if log_mul != 0.0 {
        let all = log_mul;
        let m = if arch == Arch::DeepSeek2 && all != 1.0 { all } else { 1.0 };
        mscale(stretch, m) / mscale(stretch, all)
    } else {
        mscale(stretch, 1.0)
    };
    attn_factor *= 1.0 / (1.0 + 0.1 * libm::logf(stretch));
    let start = libm::floorf(corr_dim(dims, n_ctx_orig, fast, base));
    let end = libm::ceilf(corr_dim(dims, n_ctx_orig, slow, base));
    let mscale_rope = attn_factor * (1.0 + 0.1 * libm::logf(1.0 / freq_scale));
    let attn_scale = match arch {
        Arch::DeepSeek2 => {
            let m = mscale_rope * (1.0 + 0.1 * log_mul * libm::logf(1.0 / freq_scale));
            m * m / libm::sqrtf(head_dim as f32)
        }
        _ => 1.0 / libm::sqrtf(head_dim as f32),
    };
    Ok(Some(Yarn {
        freq_scale,
        corr: [start.max(0.0), end.min(dims as f32 - 1.0)],
        mscale: mscale_rope,
        attn_scale,
    }))
}

/// The angle of pair `i` at original angle `theta`, and the scale of its
/// cos and sin.
pub fn angle(y: &Yarn, theta: f32, i: usize) -> (f32, f32) {
    let interp = y.freq_scale * theta;
    let ramp = (i as f32 - y.corr[0]) / (y.corr[1] - y.corr[0]).max(0.001);
    let mix = 1.0 - ramp.clamp(0.0, 1.0);
    (interp * (1.0 - mix) + theta * mix, y.mscale)
}
