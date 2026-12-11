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

use super::cost::ITEM;
use super::cx::Cx;
use super::form_disabled::disabled;

/* A select list of options in tree order: its option children and the
 * options of its optgroup children (HTML 4.10.7). The walk is paid for
 * from the budget of the call, and an empty list is the answer once it is gone:
 * every option of a select read for each of its options was N squared
 * steps nothing charged (NKA-2026-097). */
pub(super) fn options(cx: &Cx, select: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let Some(s) = cx.element(select) else { return out };
    if !cx.charge(s.children.len().saturating_mul(ITEM)) {
        return out;
    }
    for &c in &s.children {
        match cx.element(c).map(|n| n.tag.as_str()) {
            Some("option") => out.push(c),
            Some("optgroup") => {
                let group = &cx.dom.nodes[c].children;
                if !cx.charge(group.len().saturating_mul(ITEM)) {
                    return Vec::new();
                }
                out.extend(group.iter().copied().filter(|&o| cx.element(o).is_some_and(|n| n.tag == "option")))
            }
            _ => {}
        }
    }
    out
}

/* The select an option belongs to: its parent, or those of its optgroup. */
fn owning_select(cx: &Cx, id: usize) -> Option<usize> {
    let p = cx.element(cx.element(id)?.parent)?;
    let at = if p.tag == "optgroup" { p.parent } else { cx.element(id)?.parent };
    cx.element(at).filter(|s| s.tag == "select").map(|_| at)
}

/* Whether an option is selected (the selectedness of HTML setting algorithm).
 * In a single-choice select the last option carrying `selected` wins; with
 * none carrying it and a display size of one, the first option that is not
 * disabled is selected. A multiple select selects what carries the
 * attribute. */
pub(super) fn selected(cx: &Cx, id: usize) -> bool {
    let own = cx.element(id).is_some_and(|n| n.attr("selected").is_some());
    let Some(sel) = owning_select(cx, id) else { return own };
    if cx.dom.nodes[sel].attr("multiple").is_some() {
        return own;
    }
    chosen(cx, sel, &options(cx, sel)).contains(&id)
}

/* The options select `sel` has selected, worked out once over its list
 * `opts`: what carries the attribute in a multiple select; otherwise the
 * last carrying it, or with none, at a display size of one, the first that
 * is not disabled. */
pub(super) fn chosen(cx: &Cx, sel: usize, opts: &[usize]) -> Vec<usize> {
    let s = &cx.dom.nodes[sel];
    let marked = |o: &&usize| cx.dom.nodes[**o].attr("selected").is_some();
    if s.attr("multiple").is_some() {
        return opts.iter().filter(marked).copied().collect();
    }
    if let Some(&last) = opts.iter().rev().find(marked) {
        return alloc::vec![last];
    }
    let size = s.attr("size").and_then(|v| v.trim().parse::<u32>().ok()).filter(|&v| v > 0);
    match size.is_none_or(|v| v == 1) {
        true => opts.iter().copied().find(|&o| !disabled(cx.dom, o)).into_iter().collect(),
        false => Vec::new(),
    }
}
