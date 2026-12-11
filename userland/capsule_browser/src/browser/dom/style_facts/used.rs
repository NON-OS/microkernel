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

//! Visibility, size and margins as a node was laid out, read from its
//! facts and its box.

use alloc::format;
use alloc::string::String;

use super::super::tree::Dom;
use super::{Display, Facts};

/* Elements whose width a style sets though they sit in a line. */
const REPLACED: &[&str] =
    &["img", "input", "textarea", "select", "button", "canvas", "video", "iframe", "svg"];

impl Dom {
    /* Hidden by its own visibility or that of an ancestor, as visibility
     * is inherited (and as the page is drawn: a hidden box hides its whole
     * subtree here). */
    pub(super) fn hidden_here(&self, node: usize) -> bool {
        let mut cur = node;
        for _ in 0..512 {
            match self.facts.get(cur) {
                Some(f) if f.hidden => return true,
                _ => {}
            }
            let up = self.nodes.get(cur).map_or(0, |n| n.parent);
            if cur == 0 || up == cur {
                return false;
            }
            cur = up;
        }
        false
    }

    /* width (2) or height (3) as laid out: the content box, or the border
     * box under border-box sizing; "auto" for a box not laid out and for
     * a plain inline box, which no width applies to. */
    pub(super) fn used_size(&self, node: usize, which: usize) -> String {
        let f = &self.facts[node];
        let r = self.rects.get(node).copied().unwrap_or([0; 4]);
        let tag = self.nodes.get(node).map_or("", |n| n.tag.as_str());
        let inline = f.display == Display::Inline && !REPLACED.contains(&tag);
        if f.display == Display::None || r == [0; 4] || inline {
            return String::from("auto");
        }
        let (a, b) = if which == 2 { (3, 1) } else { (0, 2) };
        let edges = match f.border_box {
            true => 0,
            false => (f.pad[a] + f.pad[b] + f.border[a] + f.border[b]) as i64,
        };
        format!("{}px", (r[which] as i64 - edges).max(0))
    }

    /* Margin side `i` (top, right, bottom, left) as used: its pixels plus
     * its percentage of the content width of the parent, and for an auto left
     * or right margin the room the layout left on that side. */
    pub(super) fn used_margin(&self, node: usize, i: usize) -> i64 {
        let f = &self.facts[node];
        let parent = self.nodes.get(node).map_or(0, |n| n.parent);
        let p = self.facts.get(parent).copied().unwrap_or(Facts::NONE);
        let pr = self.rects.get(parent).copied().unwrap_or([0; 4]);
        let content_l = pr[0] as i64 + (p.border[3] + p.pad[3]) as i64;
        let content_w = pr[2] as i64 - (p.border[1] + p.border[3] + p.pad[1] + p.pad[3]) as i64;
        let r = self.rects.get(node).copied().unwrap_or([0; 4]);
        let laid = r != [0; 4] && pr != [0; 4];
        match (i, f.margin_auto) {
            (3, [true, _]) if laid => r[0] as i64 - content_l,
            (1, [_, true]) if laid => content_l + content_w - (r[0] + r[2]) as i64,
            (1 | 3, _) if f.margin_auto[(i == 1) as usize] => 0,
            _ => f.margin[i] as i64 + f.margin_pml[i] as i64 * content_w.max(0) / 1000,
        }
    }
}
