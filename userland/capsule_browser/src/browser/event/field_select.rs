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
//! A select's options: the values it sends, and the one the reader chose
//! (field_value).

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::browser::dom::node::{Node, NodeKind};
use crate::browser::dom::Dom;

/// What a select sends: for one that takes a single choice, the option it
/// shows (the first selected, else the first), and for a `multiple` one
/// every selected option. An option sends its value, else its text.
pub fn select_values(dom: &Dom, id: usize) -> Vec<String> {
    let Some(select) = dom.nodes.get(id) else { return Vec::new() };
    let options: Vec<&Node> = options(dom, select).collect();
    let chosen = options.iter().filter(|o| o.attr("selected").is_some());
    let picked: Vec<&&Node> = if select.attr("multiple").is_some() {
        chosen.collect()
    } else {
        chosen.chain(options.iter()).take(1).collect()
    };
    picked.into_iter().map(|o| option_value(dom, o)).collect()
}

/// The reader chose `option` of `select` from its list (select_list). A
/// select taking one choice shows it and no other; in a `multiple` one the
/// option turns on or off. Answers whether what the select sends changed,
/// which is when the page hears input and change.
pub fn choose_option(dom: &mut Dom, select: usize, option: usize) -> bool {
    let ids = option_ids(dom, select);
    if !ids.contains(&option) {
        return false;
    }
    if dom.nodes[select].attr("multiple").is_some() {
        match dom.nodes[option].attr("selected").is_some() {
            true => dom.remove_attr(option, "selected"),
            false => dom.set_attr(option, "selected", String::new()),
        }
        return true;
    }
    let shown = ids.iter().copied().find(|&o| dom.nodes[o].attr("selected").is_some());
    let was = shown.or(ids.first().copied());
    for o in ids {
        match o == option {
            true => dom.set_attr(o, "selected", String::new()),
            false => dom.remove_attr(o, "selected"),
        }
    }
    was != Some(option)
}

/* The DOM ids of a select's options, in the order options() walks them. */
pub(super) fn option_ids(dom: &Dom, select: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for &c in &dom.nodes[select].children {
        let Some(n) = dom.nodes.get(c) else { continue };
        let inner: Vec<usize> = match n.tag.as_str() {
            "optgroup" => n.children.clone(),
            _ => alloc::vec![c],
        };
        out.extend(inner.into_iter().filter(|&o| {
            dom.nodes.get(o).is_some_and(|e| e.kind == NodeKind::Element && e.tag == "option")
        }));
    }
    out
}

/* The <option> elements of a select, directly or inside an <optgroup>, in
 * document order, as layout's field_label walks them. */
pub(super) fn options<'a>(dom: &'a Dom, select: &'a Node) -> impl Iterator<Item = &'a Node> + 'a {
    let kids = move |n: &'a Node| n.children.iter().filter_map(move |&c| dom.nodes.get(c));
    kids(select)
        .flat_map(move |c| {
            let group = (c.tag == "optgroup").then(|| kids(c)).into_iter().flatten();
            core::iter::once(c).chain(group)
        })
        .filter(|o| o.kind == NodeKind::Element && o.tag == "option")
}

/* An option's value attribute, else its text with white space collapsed. */
pub(super) fn option_value(dom: &Dom, option: &Node) -> String {
    if let Some(v) = option.attr("value") {
        return v.to_string();
    }
    let mut text = String::new();
    for t in option.children.iter().filter_map(|&c| dom.nodes.get(c)) {
        if t.kind == NodeKind::Text {
            text.push_str(&t.text);
        }
    }
    let words: Vec<&str> = text.split_ascii_whitespace().collect();
    words.join(" ")
}
