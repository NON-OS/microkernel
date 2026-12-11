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

//! The tree the DOM fuzz target hands the bindings: a flat list of nodes,
//! html and body first, capped at MAX_NODES, with the walks and the small
//! selector match the callbacks answer from.

use std::sync::Mutex;

#[derive(Clone, Default)]
pub(crate) struct Node {
    pub(crate) text: bool,
    pub(crate) tag: String,
    pub(crate) data: String,
    pub(crate) attrs: Vec<(String, String)>,
    pub(crate) style: Vec<(String, String)>,
    pub(crate) kids: Vec<i32>,
    pub(crate) parent: i32,
}

static TREE: Mutex<Vec<Node>> = Mutex::new(Vec::new());
pub(crate) const MAX_NODES: usize = 4096;

pub(crate) fn tree() -> std::sync::MutexGuard<'static, Vec<Node>> {
    TREE.lock().unwrap_or_else(|e| e.into_inner())
}
pub(crate) fn reset() {
    let mut t = tree();
    t.clear();
    t.push(Node { tag: "html".into(), parent: -1, ..Node::default() });
    t.push(Node { tag: "body".into(), parent: 0, ..Node::default() });
    t[0].kids.push(1);
}
pub(crate) fn ok(t: &[Node], n: i32) -> Option<usize> {
    usize::try_from(n).ok().filter(|&i| i < t.len())
}
pub(crate) fn add(t: &mut Vec<Node>, n: Node) -> i32 {
    if t.len() >= MAX_NODES {
        return -1;
    }
    t.push(n);
    (t.len() - 1) as i32
}
pub(crate) fn detach(t: &mut [Node], c: usize) {
    if let Some(p) = ok(t, t[c].parent) {
        t[p].kids.retain(|&k| k != c as i32);
    }
    t[c].parent = -1;
}
pub(crate) fn is_under(t: &[Node], node: usize, anc: usize) -> bool {
    let mut at = node as i32;
    for _ in 0..=t.len() {
        if at == anc as i32 {
            return true;
        }
        match ok(t, at) {
            Some(i) => at = t[i].parent,
            None => return false,
        }
    }
    true
}
pub(crate) fn matches(n: &Node, sel: &str) -> bool {
    let sel = sel.trim();
    if n.text || sel.is_empty() {
        return false;
    }
    let attr = |k: &str| n.attrs.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str());
    match sel.as_bytes()[0] {
        b'#' => attr("id") == Some(&sel[1..]),
        b'.' => attr("class").is_some_and(|c| c.split_whitespace().any(|w| w == &sel[1..])),
        b'*' => true,
        _ => n.tag.eq_ignore_ascii_case(sel),
    }
}
pub(crate) fn walk(t: &[Node], from: usize, out: &mut Vec<i32>) {
    let mut stack = vec![from];
    while let Some(i) = stack.pop() {
        if out.len() > MAX_NODES {
            return;
        }
        out.push(i as i32);
        for &k in t[i].kids.iter().rev() {
            if let Some(k) = ok(t, k) {
                stack.push(k);
            }
        }
    }
}
pub(crate) fn text_of(t: &[Node], i: usize) -> String {
    let mut all = Vec::new();
    walk(t, i, &mut all);
    all.iter()
        .filter_map(|&n| ok(t, n))
        .filter(|&n| t[n].text)
        .map(|n| t[n].data.as_str())
        .collect()
}
