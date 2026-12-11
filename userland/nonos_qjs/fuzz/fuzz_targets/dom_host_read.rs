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

//! The callbacks that read the tree and the page: text, tags, markup,
//! values, styles, the walks, queries, boxes, scroll, history, media,
//! URLs, cookies and the window measures.

use core::ffi::{c_char, c_void};

use crate::dom_host_edit::{njs_dom_get_attr, njs_dom_set_attr, njs_dom_set_text};
use crate::dom_tree::*;
use crate::{owned, s, H};

host! {
    fn njs_dom_get_text(n: i32) -> *mut c_char { let t = tree(); ok(&t, n).map_or(core::ptr::null_mut(), |i| owned(&text_of(&t, i))) }
    fn njs_dom_get_tag(n: i32) -> *mut c_char { let t = tree(); ok(&t, n).filter(|&i| !t[i].text).map_or(core::ptr::null_mut(), |i| owned(&t[i].tag.to_ascii_uppercase())) }
    fn njs_dom_set_inner_html(n: i32, v: *const c_char) -> () { njs_dom_set_text(H, n, v) }
    fn njs_dom_get_inner_html(n: i32) -> *mut c_char { njs_dom_get_text(H, n) }
    fn njs_dom_get_outer_html(n: i32) -> *mut c_char { njs_dom_get_text(H, n) }
    fn njs_dom_set_value(n: i32, v: *const c_char) -> () { njs_dom_set_attr(H, n, b"value\0".as_ptr() as *const c_char, v) }
    fn njs_dom_get_value(n: i32) -> *mut c_char { njs_dom_get_attr(H, n, b"value\0".as_ptr() as *const c_char) }
    fn njs_dom_set_style(n: i32, k: *const c_char, v: *const c_char) -> () {
        let (k, v) = (s(k), s(v)); let mut t = tree();
        if let Some(i) = ok(&t, n) { t[i].style.retain(|(a, _)| *a != k); t[i].style.push((k, v)) }
    }
    fn njs_dom_get_style(n: i32, k: *const c_char) -> *mut c_char {
        let k = s(k); let t = tree();
        ok(&t, n).and_then(|i| t[i].style.iter().find(|(a, _)| *a == k)).map_or(core::ptr::null_mut(), |(_, v)| owned(v))
    }
    fn njs_dom_computed(n: i32, k: *const c_char) -> *mut c_char { njs_dom_get_style(H, n, k) }
    fn njs_dom_parent(n: i32) -> i32 { let t = tree(); ok(&t, n).map_or(-1, |i| t[i].parent) }
    fn njs_dom_child_count(n: i32) -> i32 { let t = tree(); ok(&t, n).map_or(0, |i| t[i].kids.len() as i32) }
    fn njs_dom_child_at(n: i32, at: i32) -> i32 { let t = tree(); ok(&t, n).and_then(|i| t[i].kids.get(usize::try_from(at).ok()?).copied()).unwrap_or(-1) }
    fn njs_dom_last_child(n: i32) -> i32 { let t = tree(); ok(&t, n).and_then(|i| t[i].kids.last().copied()).unwrap_or(-1) }
    fn njs_dom_next_sibling(n: i32) -> i32 {
        let t = tree(); let Some(i) = ok(&t, n) else { return -1 }; let Some(p) = ok(&t, t[i].parent) else { return -1 };
        let at = t[p].kids.iter().position(|&k| k == n); at.and_then(|a| t[p].kids.get(a + 1).copied()).unwrap_or(-1)
    }
    fn njs_dom_prev_sibling(n: i32) -> i32 {
        let t = tree(); let Some(i) = ok(&t, n) else { return -1 }; let Some(p) = ok(&t, t[i].parent) else { return -1 };
        let at = t[p].kids.iter().position(|&k| k == n); at.and_then(|a| a.checked_sub(1)).and_then(|a| t[p].kids.get(a).copied()).unwrap_or(-1)
    }
    fn njs_dom_node_kind(n: i32) -> i32 { let t = tree(); ok(&t, n).map_or(0, |i| if t[i].text { 3 } else if t[i].tag == "#fragment" { 11 } else { 1 }) }
    fn njs_dom_contains(n: i32, o: i32) -> i32 { let t = tree(); match (ok(&t, n), ok(&t, o)) { (Some(a), Some(b)) => is_under(&t, b, a) as i32, _ => 0 } }
    fn njs_dom_matches(n: i32, sel: *const c_char) -> i32 { let sel = s(sel); let t = tree(); ok(&t, n).is_some_and(|i| matches(&t[i], &sel)) as i32 }
    fn njs_dom_closest(n: i32, sel: *const c_char) -> i32 {
        let sel = s(sel); let t = tree(); let mut at = n;
        for _ in 0..=t.len() { match ok(&t, at) { Some(i) if matches(&t[i], &sel) => return at, Some(i) => at = t[i].parent, None => return -1 } }
        -1
    }
    fn njs_dom_get_by_id(id: *const c_char) -> i32 { let sel = format!("#{}\0", s(id).replace('\0', "")); njs_dom_query(H, sel.as_ptr() as *const c_char) }
    fn njs_dom_query(sel: *const c_char) -> i32 {
        let sel = s(sel); let t = tree(); let mut all = Vec::new(); walk(&t, 0, &mut all);
        all.into_iter().find(|&n| ok(&t, n).is_some_and(|i| matches(&t[i], &sel))).unwrap_or(-1)
    }
    fn njs_dom_query_all(sel: *const c_char, out: *mut i32, max: i32) -> i32 {
        let sel = s(sel); let t = tree(); let mut all = Vec::new(); walk(&t, 0, &mut all);
        let hits: Vec<i32> = all.into_iter().filter(|&n| ok(&t, n).is_some_and(|i| matches(&t[i], &sel))).collect();
        let n = hits.len().min(usize::try_from(max).unwrap_or(0));
        if !out.is_null() { core::ptr::copy_nonoverlapping(hits.as_ptr(), out, n) }
        n as i32
    }
    fn njs_dom_box(n: i32, which: i32) -> i32 { (n.wrapping_mul(7) ^ which) & 0xFFF }
    fn njs_dom_scroll_y() -> i32 { 0 }
    fn njs_dom_scroll_to(y: i32) -> i32 { y.max(0) }
    fn njs_dom_scroll_into_view(_n: i32, _b: i32) -> i32 { 0 }
    fn njs_dom_history(_w: i32) -> i32 { 1 }
    fn njs_dom_media_matches(q: *const c_char) -> i32 { s(q).contains("min-width") as i32 }
    fn njs_dom_base_url() -> *mut c_char { owned("https://example.test/page.html") }
    fn njs_dom_resolve(rel: *const c_char) -> *mut c_char { owned(&format!("https://example.test/{}", s(rel))) }
    fn njs_dom_cookie_get() -> *mut c_char { owned("a=1; b=2") }
    fn njs_dom_cookie_set(_l: *const c_char) -> () {}
    fn njs_dom_window(which: i32) -> i32 { match which { 0 => 1280, 1 => 800, 2 => 4, _ => 0 } }
}
