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
//! The ink of the duration beside a command block.
//! Where the keyboard's element is: the box a focus ring is drawn round and a
//! keyboard click lands in, and the link it sits in.

use super::tree::Dom;

/// Parent hops a walk up the tree takes before giving up; a script can build
/// a parent chain that loops.
const MAX_HOPS: u32 = 512;

impl Dom {
    /// The box round `id` and everything inside it, from the rectangles last
    /// painted. A link's own node paints nothing; its text does, one fragment
    /// a line, so the box is the union of every laid-out node under it. None
    /// when nothing of it was laid out.
    pub fn focus_box(&self, id: usize) -> Option<[i32; 4]> {
        let mut out: Option<[i32; 4]> = None;
        for (n, r) in self.rects.iter().enumerate() {
            if r[2] <= 0 || r[3] <= 0 || !self.within(n, id) {
                continue;
            }
            out = Some(match out {
                None => *r,
                Some(c) => {
                    let (x, y) = (c[0].min(r[0]), c[1].min(r[1]));
                    let right = (c[0] + c[2]).max(r[0] + r[2]);
                    [x, y, right - x, (c[1] + c[3]).max(r[1] + r[3]) - y]
                }
            });
        }
        out
    }

    /// The href of the link `id` is, or sits in.
    pub fn link_of(&self, id: usize) -> Option<&str> {
        let mut n = id;
        for _ in 0..MAX_HOPS {
            let node = self.nodes.get(n)?;
            if node.tag == "a" {
                if let Some(href) = node.attr("href") {
                    return Some(href);
                }
            }
            if n == 0 || node.parent == n {
                return None;
            }
            n = node.parent;
        }
        None
    }

    /// `node` is `anc` or under it.
    fn within(&self, mut node: usize, anc: usize) -> bool {
        for _ in 0..MAX_HOPS {
            if node == anc {
                return true;
            }
            match self.nodes.get(node) {
                Some(n) if node != 0 && n.parent != node => node = n.parent,
                _ => return false,
            }
        }
        false
    }
}
