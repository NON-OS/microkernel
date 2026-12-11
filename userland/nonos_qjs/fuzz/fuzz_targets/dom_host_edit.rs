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

//! The callbacks that build and change the tree: create, append, insert,
//! remove, replace, clone, and the attributes and text of a node.

use core::ffi::{c_char, c_void};

use crate::dom_tree::*;
use crate::{owned, s, H};

host! {
    fn njs_dom_create_element(tag: *const c_char) -> i32 { let n = Node { tag: s(tag), parent: -1, ..Node::default() }; add(&mut tree(), n) }
    fn njs_dom_create_text(v: *const c_char) -> i32 { let n = Node { text: true, data: s(v), parent: -1, ..Node::default() }; add(&mut tree(), n) }
    fn njs_dom_create_fragment() -> i32 { let n = Node { tag: "#fragment".into(), parent: -1, ..Node::default() }; add(&mut tree(), n) }
    fn njs_dom_body() -> i32 { 1 }
    fn njs_dom_append(p: i32, c: i32) -> () { njs_dom_insert_before(H, p, c, -1) }
    fn njs_dom_insert_before(p: i32, c: i32, before: i32) -> () {
        let mut t = tree();
        let (Some(pi), Some(ci)) = (ok(&t, p), ok(&t, c)) else { return };
        if t[pi].text || is_under(&t, pi, ci) { return }
        detach(&mut t, ci);
        let at = t[pi].kids.iter().position(|&k| k == before).unwrap_or(t[pi].kids.len());
        t[pi].kids.insert(at, c);
        t[ci].parent = p;
    }
    fn njs_dom_remove_child(p: i32, c: i32) -> () { let mut t = tree(); if let Some(ci) = ok(&t, c) { if t[ci].parent == p { detach(&mut t, ci) } } }
    fn njs_dom_replace_child(p: i32, fresh: i32, old: i32) -> i32 {
        njs_dom_insert_before(H, p, fresh, old);
        njs_dom_remove_child(H, p, old);
        old
    }
    fn njs_dom_clone_node(n: i32, deep: i32) -> i32 {
        let mut t = tree();
        let Some(i) = ok(&t, n) else { return -1 };
        let mut copy = t[i].clone();
        copy.parent = -1;
        let kids = std::mem::take(&mut copy.kids);
        let at = add(&mut t, copy);
        if deep != 0 && at >= 0 {
            for k in kids { if let Some(k) = ok(&t, k) { let mut c = t[k].clone(); c.kids.clear(); c.parent = at; let ci = add(&mut t, c); if ci >= 0 { t[at as usize].kids.push(ci) } } }
        }
        at
    }
    fn njs_dom_set_attr(n: i32, k: *const c_char, v: *const c_char) -> () {
        let (k, v) = (s(k), s(v));
        let mut t = tree();
        if let Some(i) = ok(&t, n) { t[i].attrs.retain(|(a, _)| *a != k); t[i].attrs.push((k, v)) }
    }
    fn njs_dom_remove_attr(n: i32, k: *const c_char) -> () { let k = s(k); let mut t = tree(); if let Some(i) = ok(&t, n) { t[i].attrs.retain(|(a, _)| *a != k) } }
    fn njs_dom_get_attr(n: i32, k: *const c_char) -> *mut c_char {
        let k = s(k); let t = tree();
        ok(&t, n).and_then(|i| t[i].attrs.iter().find(|(a, _)| *a == k)).map_or(core::ptr::null_mut(), |(_, v)| owned(v))
    }
    fn njs_dom_has_attr(n: i32, k: *const c_char) -> i32 { let k = s(k); let t = tree(); ok(&t, n).is_some_and(|i| t[i].attrs.iter().any(|(a, _)| *a == k)) as i32 }
    fn njs_dom_attr_count(n: i32) -> i32 { let t = tree(); ok(&t, n).map_or(0, |i| t[i].attrs.len() as i32) }
    fn njs_dom_attr_name_at(n: i32, at: i32) -> *mut c_char {
        let t = tree();
        ok(&t, n).and_then(|i| t[i].attrs.get(usize::try_from(at).ok()?)).map_or(core::ptr::null_mut(), |(a, _)| owned(a))
    }
    fn njs_dom_set_text(n: i32, v: *const c_char) -> () {
        let v = s(v); let mut t = tree();
        let Some(i) = ok(&t, n) else { return };
        if t[i].text { t[i].data = v; return }
        for k in std::mem::take(&mut t[i].kids) { if let Some(k) = ok(&t, k) { t[k].parent = -1 } }
        let c = add(&mut t, Node { text: true, data: v, parent: n, ..Node::default() });
        if c >= 0 { t[i].kids.push(c) }
    }
}
