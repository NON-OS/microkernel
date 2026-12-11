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

//! The lit frame kept while what it was lit from stays the same. Every pass
//! after the geometry (wet streets, bloom, light, focus) reads only the
//! G-buffer the geometry wrote, so a G-buffer equal to the last one lights to
//! the same frame, and the last frame is kept instead of lit again: frames
//! are the same as lighting each one afresh, at the cost of one comparison.

use super::gbuf::Gbuf;

/// The G-buffer, and whether focus was on, that the kept frame was lit from.
#[derive(Default)]
pub struct Lit {
    from: Option<(Gbuf, bool)>,
}

/// Whether `a` and `b` hold the every input of the same picture.
fn same(a: &Gbuf, b: &Gbuf) -> bool {
    a.w == b.w
        && a.h == b.h
        && a.albedo == b.albedo
        && a.emit == b.emit
        && a.depth == b.depth
        && a.kind == b.kind
        && a.lift == b.lift
}

impl Lit {
    /// Whether the kept frame was lit from `g` with focus `focus`.
    pub fn holds(&self, g: &Gbuf, focus: bool) -> bool {
        self.from.as_ref().is_some_and(|(kept, f)| *f == focus && same(kept, g))
    }

    /// The frame just lit was lit from `g` with focus `focus`.
    pub fn keep(&mut self, g: &Gbuf, focus: bool) {
        if !self.from.as_ref().is_some_and(|(kept, _)| kept.w == g.w && kept.h == g.h) {
            self.from = Some((Gbuf::new(g.w, g.h), focus));
        }
        if let Some((kept, f)) = &mut self.from {
            kept.albedo.copy_from_slice(&g.albedo);
            kept.emit.copy_from_slice(&g.emit);
            kept.depth.copy_from_slice(&g.depth);
            kept.kind.copy_from_slice(&g.kind);
            kept.lift.copy_from_slice(&g.lift);
            *f = focus;
        }
    }

    /// Forget the kept frame: the next one is lit afresh.
    pub fn forget(&mut self) {
        self.from = None;
    }
}
