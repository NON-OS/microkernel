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

use alloc::vec::Vec;

use super::attr::attr;
use super::fill::pay;
use super::geom::points;
use super::path::parse_path;
use super::shapes::shape_polys;
use super::state::Paint;
use super::walk::{container, Walk};
use super::xml::Tag;

impl Walk<'_, '_> {
    /// Handle one opening tag under inherited state `cur`: open a group,
    /// paint a shape or path, or paint what a `use` names. False when the
    /// element and its subtree are not to be painted: a clip-path that
    /// does not resolve hides them.
    pub(super) fn element(
        &mut self,
        tag: &Tag,
        cur: Paint,
        stack: &mut Vec<(Paint, bool)>,
    ) -> bool {
        let mut p = cur.derive(tag.attrs, self.defs);
        let clip = attr(tag.attrs, "clip-path").filter(|v| v.trim() != "none");
        /* Geometry is paid for whether or not it paints: a path costs its
         * text before it is parsed and its points once it is. An unpainted
         * or off-band path cost nothing, and a `use` fan-out parsed one
         * large path some hundred thousand times a band. */
        let polys = match tag.name {
            "path" => match attr(tag.attrs, "d") {
                Some(d) if pay(&mut self.work, d.len() as u64) => Some(parse_path(d)),
                Some(_) => return true,
                None => None,
            },
            "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon" => {
                Some(shape_polys(tag.name, tag.attrs))
            }
            _ => None,
        };
        if let Some(polys) = polys {
            if pay(&mut self.work, points(&polys)) {
                self.draw(&polys, &p, clip);
            }
            return true;
        }
        if !container(tag.name) && tag.name != "use" {
            return true;
        }
        let owned = match clip {
            Some(v) => match self.group_clip(v, &mut p, cur) {
                Some(()) => true,
                None => return false,
            },
            None => false,
        };
        if tag.name == "use" {
            self.use_ref(tag.attrs, p);
            if owned {
                self.masks.pop();
            }
        } else if !tag.self_closing {
            stack.push((p, owned));
        } else if owned {
            self.masks.pop();
        }
        true
    }
}
