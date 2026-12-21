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

//! What a form control holds, as the reader sees it and a submit sends it.
//!
//! Typing keeps a field's text in its `value` attribute, and a submit used
//! to read only that. A textarea the page filled in (the text of a comment
//! being edited) has its text as children and no such attribute, so it was
//! sent empty, and the first key typed into it wiped what it showed. A
//! select has no value attribute at all: the option it shows was never what
//! it sent, which was nothing.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::browser::dom::node::NodeKind;
use crate::browser::dom::Dom;

#[path = "field_select.rs"]
mod select;
pub use select::{choose_option, select_values};
use select::{option_ids, option_value};

/// The text of a text field or textarea: what typing left in its value
/// attribute, else for a textarea the text the page wrote in it.
pub fn field_text(dom: &Dom, id: usize) -> String {
    let Some(node) = dom.nodes.get(id) else { return String::new() };
    if let Some(v) = node.attr("value") {
        return v.to_string();
    }
    if node.tag != "textarea" {
        return String::new();
    }
    let mut out = String::new();
    for t in node.children.iter().filter_map(|&c| dom.nodes.get(c)) {
        if t.kind == NodeKind::Text {
            out.push_str(&t.text);
        }
    }
    out
}

/// A control's `value` as a script reads it: a text field's or textarea's
/// text, the value a select sends (the first, for a `multiple` one), an
/// option's value, else the value attribute.
pub fn control_value(dom: &Dom, id: usize) -> String {
    match dom.nodes.get(id).map(|n| n.tag.as_str()) {
        Some("input" | "textarea") => field_text(dom, id),
        Some("select") => select_values(dom, id).into_iter().next().unwrap_or_default(),
        Some("option") => option_value(dom, &dom.nodes[id]),
        Some(_) => dom.nodes[id].attr("value").unwrap_or("").to_string(),
        None => String::new(),
    }
}

/// A script's `el.value = v`. A select chooses its first option sending
/// `v` and no other; when none sends it the choice stays as it was, where
/// a browser would show no choice at all, which this select cannot draw.
/// Any other control keeps `v` as its value.
pub fn set_control_value(dom: &mut Dom, id: usize, v: &str) {
    let Some(node) = dom.nodes.get(id) else { return };
    if node.tag != "select" {
        dom.set_attr(id, "value", String::from(v));
        return;
    }
    let ids: Vec<usize> = option_ids(dom, id);
    let Some(pick) = ids.iter().copied().find(|&o| option_value(dom, &dom.nodes[o]) == v) else {
        return;
    };
    for o in ids {
        match o == pick {
            true => dom.set_attr(o, "selected", String::new()),
            false => dom.remove_attr(o, "selected"),
        }
    }
}
