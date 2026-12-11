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

//! Opening the list of a select: a row for each option and optgroup
//! heading, the shown option highlighted.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_toolkit::widgets::Pointer;

use super::{Row, SelectList, MAX_ROWS};
use crate::browser::dom::node::{Node, NodeKind};
use crate::browser::dom::Dom;

impl SelectList {
    /// The list for `select`, highlighting the option it shows. None for
    /// anything but a select, a disabled one, or one with nothing to choose.
    pub fn open(dom: &Dom, select: usize) -> Option<SelectList> {
        let s = dom.nodes.get(select)?;
        if s.kind != NodeKind::Element || s.tag != "select" || s.attr("disabled").is_some() {
            return None;
        }
        let mut rows = Vec::new();
        for &c in &s.children {
            let Some(n) = dom.nodes.get(c).filter(|n| n.kind == NodeKind::Element) else {
                continue;
            };
            match n.tag.as_str() {
                "option" => rows.push(option_row(dom, c, false)),
                "optgroup" => {
                    let off = n.attr("disabled").is_some();
                    let label = n.attr("label").unwrap_or("");
                    rows.push(Row {
                        id: c,
                        label: String::from(label),
                        disabled: true,
                        heading: true,
                        selected: false,
                    });
                    for &o in &n.children {
                        let is_option = dom
                            .nodes
                            .get(o)
                            .is_some_and(|e| e.kind == NodeKind::Element && e.tag == "option");
                        if is_option {
                            rows.push(option_row(dom, o, off));
                        }
                    }
                }
                _ => {}
            }
        }
        let options = rows.iter().filter(|r| !r.heading);
        let shown = options.clone().find(|r| r.selected).or(options.clone().next())?.id;
        let hi = rows.iter().position(|r| r.id == shown).unwrap_or(0);
        let multiple = s.attr("multiple").is_some();
        let (widest, fits, pointer) = (0, MAX_ROWS, Pointer::new());
        let mut list = SelectList { select, rows, hi, first: 0, multiple, widest, fits, pointer };
        list.keep_in_view();
        Some(list)
    }
}

fn option_row(dom: &Dom, id: usize, group_off: bool) -> Row {
    let n = &dom.nodes[id];
    Row {
        id,
        label: option_label(dom, n),
        disabled: group_off || n.attr("disabled").is_some(),
        heading: false,
        selected: n.attr("selected").is_some(),
    }
}

/* What an option shows: its label attribute, else its text with white
 * space collapsed. */
fn option_label(dom: &Dom, n: &Node) -> String {
    if let Some(l) = n.attr("label").filter(|l| !l.is_empty()) {
        return String::from(l);
    }
    let mut text = String::new();
    for t in n.children.iter().filter_map(|&c| dom.nodes.get(c)) {
        if t.kind == NodeKind::Text {
            text.push_str(&t.text);
        }
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ")
}
