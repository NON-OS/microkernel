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

//! What a tab holds while it is out of view, counted by the allocator, on
//! pages of every shape the engine lays out, and the room below which one
//! is unloaded to save memory (ui/tab_rest.rs) against what laying out a
//! page in view takes at its peak. Its own binary, as the count is the
//! whole process's.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};

use capsule_browser_proofs::browser::css::{collect_css, CssCache};
use capsule_browser_proofs::browser::dom::{self, Dom};
use capsule_browser_proofs::browser::layout::boxmodel::{build, layout, BoxDocument};
use capsule_browser_proofs::browser::ui::tab_rest::ROOM_FLOOR;

struct Counted;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static TOP: AtomicUsize = AtomicUsize::new(0);
/* One measure at a time: the count is the whole process's. */
static ONE: Mutex<()> = Mutex::new(());

fn grew(n: usize) {
    TOP.fetch_max(LIVE.fetch_add(n, Relaxed) + n, Relaxed);
}

// SAFETY: every call is passed to System unchanged; the counting only
// reads sizes, so the contract of System is the whole of this one.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        grew(l.size());
        // SAFETY: the `alloc` request of the caller, passed to System unchanged.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        // SAFETY: `p` came from System through this allocator with this layout,
        // as the caller `dealloc` contract says.
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        /* The block moves: old and new are held at once. */
        grew(n);
        // SAFETY: `p` came from System through this allocator with this layout,
        // and `n` is that of the caller, as `realloc` contract says.
        let q = unsafe { System.realloc(p, l, n) };
        LIVE.fetch_sub(l.size(), Relaxed);
        q
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

const VIEW: (u32, u32) = (1280, 800);

/// The most `f` takes at once above what was held before it.
fn peak(f: impl FnOnce()) -> u64 {
    let before = LIVE.load(Relaxed);
    TOP.store(before, Relaxed);
    f();
    (TOP.load(Relaxed) - before) as u64
}

/// One relayout as event/relayout/pass.rs runs it: restyle, build the
/// boxes, lay them out, and the new display list in place of `shown`.
fn relayout(dom: &Dom, cache: &mut Option<CssCache>, shown: &mut Option<BoxDocument>, print: u64) {
    let mut css = || collect_css(dom);
    let _ = CssCache::restyle(cache, dom, &mut css, VIEW, (print, print), (false, None));
    let s = cache.as_ref().and_then(CssCache::styled).expect("styled");
    let root = build(dom, &s.styles, &s.bg_images, &s.svg_paint, &s.grids, &s.pseudos, &|_| None);
    let doc = layout(&root, VIEW);
    drop(root);
    *shown = Some(doc);
}

fn large_page(bytes: usize) -> String {
    let head = "<!doctype html><title>Large page</title>\n";
    let line = "<p>NONOS fetch host: a line of a large page.</p>\n";
    let mut s = String::from(head);
    s.push_str(&line.repeat((bytes - head.len()) / line.len()));
    s.push_str(&" ".repeat(bytes - s.len()));
    s
}

fn repeat(bytes: usize, head: &str, unit: &str, tail: &str) -> String {
    let n = (bytes - head.len() - tail.len()) / unit.len();
    [head, &unit.repeat(n), tail].concat()
}

/// Pages of each shape the engine lays out, `bytes` long: text in long and
/// short paragraphs, lists of links, runs of inline elements, nested
/// blocks, tables, a script and author styles.
fn shapes(bytes: usize) -> Vec<(&'static str, String)> {
    let h = "<!doctype html><title>t</title>";
    let words = format!("<p>{}</p>\n", "word ".repeat(80));
    let item = "<li><a href=\"/x\">a link</a> and <b>bold</b> text</li>\n";
    let styled = "<div class=\"c\" style=\"color:red;padding:2px;border:1px solid #000\">styled \
                  words here</div>\n";
    let sheet = format!("{h}<style>.c{{margin:4px;display:flex}}</style>");
    vec![
        ("short paragraphs", large_page(bytes)),
        ("long paragraphs", repeat(bytes, h, &words, "")),
        ("list", repeat(bytes, &format!("{h}<ul>"), item, "</ul>")),
        ("spans", repeat(bytes, &format!("{h}<p>"), "<span>w</span> ", "</p>")),
        ("blocks", repeat(bytes, h, "<div><div><div>x</div></div></div>\n", "")),
        (
            "table",
            repeat(bytes, &format!("{h}<table>"), "<tr><td>a</td><td>bb</td></tr>\n", "</table>"),
        ),
        ("script", repeat(bytes, &format!("{h}<p>hi</p><script>"), "var x = 1;\n", "</script>")),
        ("styled", repeat(bytes, &sheet, styled, "")),
    ]
}

/// What `dom` keeps while its tab is at rest, its styles and laid-out
/// boxes held as a tab holds them, and the most laying it out took at
/// once, both above what was held before.
fn kept(dom: &Dom) -> (u64, u64) {
    let before = LIVE.load(Relaxed);
    let (mut cache, mut shown) = (None, None);
    let top = peak(|| relayout(dom, &mut cache, &mut shown, 1));
    let rest = (LIVE.load(Relaxed) - before) as u64;
    drop((cache, shown));
    (rest, top)
}

/// `page` parsed and laid out: what its tab holds at rest and
/// the most it took at once, its DOM in both.
fn tab(page: &str) -> (u64, u64) {
    let before = LIVE.load(Relaxed);
    let d = dom::parse(page.as_bytes());
    let dom_bytes = (LIVE.load(Relaxed) - before) as u64;
    let (rest, top) = kept(&d);
    (dom_bytes + rest, dom_bytes + top)
}

#[test]
fn the_room_a_tab_is_unloaded_below_lays_out_a_100_kb_page() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    for (name, page) in shapes(100_000) {
        let (_, top) = tab(&page);
        assert!(top <= ROOM_FLOOR, "{name}: {top} bytes at its peak, floor {ROOM_FLOOR}");
    }
}

#[test]
fn a_tab_at_rest_holds_less_than_its_peak() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    for (name, page) in shapes(50_000) {
        let (rest, top) = tab(&page);
        assert!(rest > 0 && rest <= top, "{name}: {rest} at rest, {top} at its peak");
    }
}

#[test]
#[ignore = "a measure, run by hand: prints each tab's memory"]
fn each_tab_s_memory_at_rest() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    for bytes in [50_000usize, 100_000, 200_000, 500_000] {
        for (name, page) in shapes(bytes) {
            let (rest, top) = tab(&page);
            println!("TAB {bytes} {name}: at rest {} KiB, peak {} KiB", rest / 1024, top / 1024);
        }
    }
}
