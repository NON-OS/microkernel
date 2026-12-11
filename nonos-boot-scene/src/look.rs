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

//! The colours the scene is lit with, from the brand tokens, and how hard
//! the mark glows: the boot state sets them, a refusal turns them to a calm
//! red and puts the light out.

use crate::math::{v3, V3};

#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// The body of the mark, the light at its edges, and the sky it mirrors.
    pub body: V3,
    pub light: V3,
    pub sky: V3,
    /// 0 at rest to 1 at a pulse: the rim and the glow follow it.
    pub energy: f32,
    /// The glow the rays gather around the mark.
    pub halo: f32,
    /// Where a sweep of light crosses the face, in mark units, while a beat
    /// runs one.
    pub sweep: Option<f32>,
}

/// An ARGB token as linear light, near enough: each channel squared.
pub fn linear(argb: u32) -> V3 {
    let c = |s: u32| {
        let v = ((argb >> s) & 0xFF) as f32 / 255.0;
        v * v
    };
    v3(c(16), c(8), c(0))
}

impl Look {
    /// NØNOS Cyan on a graphite body.
    pub fn cyan(energy: f32) -> Look {
        Look {
            body: v3(0.010, 0.011, 0.013),
            light: linear(nonos_brand_spec::palette::CYAN),
            sky: linear(nonos_brand_spec::palette::DEEP_TEAL),
            energy,
            halo: 0.25 + 0.6 * energy,
            sweep: None,
        }
    }

    /// A refusal: the red token, dim, with no halo.
    pub fn refused() -> Look {
        Look {
            body: v3(0.010, 0.008, 0.008),
            light: linear(nonos_brand_spec::palette::BAD) * 0.55,
            sky: v3(0.02, 0.01, 0.01),
            energy: 0.0,
            halo: 0.12,
            sweep: None,
        }
    }
}
