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

//! Keeping the facts of every node after a layout, and the value
//! `getComputedStyle` reads for one property of one node.

use alloc::format;
use alloc::string::String;
use alloc::vec;

use super::super::tree::Dom;
use super::names::{display_name, four, pos_name, rgb, share, trim};
use super::Facts;

impl Dom {
    /// Keep the cascade result of every node, by node id, from the layout
    /// just made.
    pub fn record_facts<F: Fn(usize) -> Facts>(&mut self, of: F) {
        self.facts = vec![Facts::NONE; self.nodes.len()];
        for (id, f) in self.facts.iter_mut().enumerate() {
            *f = of(id);
        }
    }

    /// `getComputedStyle(node).getPropertyValue(prop)` for the properties
    /// kept here (`prop` in its CSS spelling), resolved as browsers do:
    /// colours as rgb(), lengths in px, width and height as laid out.
    /// None for a property not kept, or a node with no facts yet.
    pub fn computed_value(&self, node: usize, prop: &str) -> Option<String> {
        let f = self.facts.get(node)?;
        let px = |v: i64| format!("{}px", v);
        let side = |i: usize| self.used_margin(node, i);
        Some(match prop {
            "display" => String::from(display_name(f.display)),
            "visibility" => String::from(if self.hidden_here(node) { "hidden" } else { "visible" }),
            "position" => String::from(pos_name(f.position)),
            "color" => rgb(f.color),
            "background-color" => rgb(f.bg),
            "font-size" => format!("{}px", trim(f.font_px)),
            "font-weight" => String::from(if f.bold { "700" } else { "400" }),
            "font-style" => String::from(if f.italic { "italic" } else { "normal" }),
            "opacity" => share(f.opacity),
            "box-sizing" => String::from(if f.border_box { "border-box" } else { "content-box" }),
            "width" => self.used_size(node, 2),
            "height" => self.used_size(node, 3),
            "margin-top" => px(side(0)),
            "margin-right" => px(side(1)),
            "margin-bottom" => px(side(2)),
            "margin-left" => px(side(3)),
            "margin" => four([side(0), side(1), side(2), side(3)]),
            "padding-top" => px(f.pad[0] as i64),
            "padding-right" => px(f.pad[1] as i64),
            "padding-bottom" => px(f.pad[2] as i64),
            "padding-left" => px(f.pad[3] as i64),
            "padding" => four(f.pad.map(|v| v as i64)),
            "border-top-width" => px(f.border[0] as i64),
            "border-right-width" => px(f.border[1] as i64),
            "border-bottom-width" => px(f.border[2] as i64),
            "border-left-width" => px(f.border[3] as i64),
            _ => return None,
        })
    }
}
