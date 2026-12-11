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

//! Any script a page could carry, run with the browser C DOM bindings
//! (vendor/dom_*.inc, 2,426 lines) installed over a real tree: elements,
//! text, attributes and styles a script can create, move, clone, query and
//! remove. The bindings trust nothing the host or the script hands them;
//! the host here answers as the browser does, with -1 for no node and
//! node ids that may be stale. Same heap, stack and budget as js_eval.

#![no_main]

use core::ffi::{c_char, c_void, CStr};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use libfuzzer_sys::fuzz_target;
use nonos_qjs::{Engine, Limits};

static START: OnceLock<Instant> = OnceLock::new();
extern "C" fn clock() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}
extern "C" fn wall() -> i64 {
    1_767_225_600_000 + clock() as i64
}

#[derive(Clone, Default)]
struct Node {
    text: bool,
    tag: String,
    data: String,
    attrs: Vec<(String, String)>,
    style: Vec<(String, String)>,
    kids: Vec<i32>,
    parent: i32,
}

static TREE: Mutex<Vec<Node>> = Mutex::new(Vec::new());
const MAX_NODES: usize = 4096;

fn tree() -> std::sync::MutexGuard<'static, Vec<Node>> {
    TREE.lock().unwrap_or_else(|e| e.into_inner())
}
fn reset() {
    let mut t = tree();
    t.clear();
    t.push(Node { tag: "html".into(), parent: -1, ..Node::default() });
    t.push(Node { tag: "body".into(), parent: 0, ..Node::default() });
    t[0].kids.push(1);
}
fn ok(t: &[Node], n: i32) -> Option<usize> {
    usize::try_from(n).ok().filter(|&i| i < t.len())
}
unsafe fn s(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    CStr::from_ptr(p).to_string_lossy().into_owned()
}
extern "C" {
    fn malloc(n: usize) -> *mut u8;
}
fn owned(v: &str) -> *mut c_char {
    // SAFETY: `p` is checked non-null, and malloc gave it v.len() + 1
    // bytes: the copy and the NUL fill exactly that.
    unsafe {
        let p = malloc(v.len() + 1);
        assert!(!p.is_null(), "malloc");
        core::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
        *p.add(v.len()) = 0;
        p as *mut c_char
    }
}
fn add(t: &mut Vec<Node>, n: Node) -> i32 {
    if t.len() >= MAX_NODES {
        return -1;
    }
    t.push(n);
    (t.len() - 1) as i32
}
fn detach(t: &mut [Node], c: usize) {
    if let Some(p) = ok(t, t[c].parent) {
        t[p].kids.retain(|&k| k != c as i32);
    }
    t[c].parent = -1;
}
fn is_under(t: &[Node], node: usize, anc: usize) -> bool {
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
fn matches(n: &Node, sel: &str) -> bool {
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
fn walk(t: &[Node], from: usize, out: &mut Vec<i32>) {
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
fn text_of(t: &[Node], i: usize) -> String {
    let mut all = Vec::new();
    walk(t, i, &mut all);
    all.iter().filter_map(|&n| ok(t, n)).filter(|&n| t[n].text).map(|n| t[n].data.as_str()).collect()
}

/// The host pointer the callbacks ignore, for one callback calling another.
const H: *mut c_void = core::ptr::null_mut();

macro_rules! host {
    ($(fn $name:ident($($a:ident: $ty:ty),*) -> $r:ty $body:block)*) => {$(
        #[no_mangle]
        pub unsafe extern "C" fn $name(_h: *mut c_void $(, $a: $ty)*) -> $r $body
    )*};
}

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
}

const HEAP: usize = 32 * 1024 * 1024;
const STACK: usize = 1024 * 1024;
const BUDGET_MS: u64 = 200;

fuzz_target!(|data: &[u8]| {
    let Ok(code) = core::str::from_utf8(data) else { return };
    reset();
    let limits = Limits { memory: HEAP, stack: STACK, budget_ms: BUDGET_MS, clock, wall };
    let Some(e) = Engine::with_limits(limits) else { return };
    // SAFETY: no callback reads the host pointer, since the tree is the
    // static above, so a dangling non-null address is never followed.
    unsafe { e.install_dom(1 as *mut c_void) };
    let _ = e.eval(code);
    let _ = e.dispatch_event(1, "click");
    let _ = e.flush_timers(clock() + 60_000);
    let _ = e.take_stop();
});
