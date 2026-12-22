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
//! A packed sprite read back (sprite_pack.rs): what it holds, and every
//! pixel it drew in order at a flicker tick, its light and its flicker set
//! where they fall, with no lookup.

use super::{Px, Sprite};
use crate::gbuf::Texel;

impl Sprite {
    /// The bytes the sprite holds.
    pub fn bytes(&self) -> usize {
        self.albedo.len() * 9 + self.emit.len() * 8 + self.spans.len() * 6 + self.flicker.len() * 24
    }

    /// Every pixel the sprite drew, in order, as it is at tick `t`.
    pub fn each(&self, t: u8, mut f: impl FnMut(Px)) {
        let mut emit = self.emit.iter().peekable();
        let mut patch = self.flicker.iter().filter(|p| p.tick == t).peekable();
        let mut i = 0u32;
        for &(y, x0, len) in &self.spans {
            for x in x0..x0 + len {
                let k = i as usize;
                let mut texel = Texel { albedo: self.albedo[k], emit: 0 };
                if emit.peek().is_some_and(|e| e.0 == i) {
                    texel.emit = emit.next().map_or(0, |e| e.1);
                }
                if patch.peek().is_some_and(|p| p.i == i) {
                    texel = patch.next().map_or(texel, |p| p.texel);
                }
                let depth = self.near + self.depth[k] as i32;
                f(Px {
                    at: (x as i64, y as i64),
                    depth,
                    kind: self.kind[k],
                    lift: self.lift[k],
                    texel,
                });
                i += 1;
            }
        }
    }
}
