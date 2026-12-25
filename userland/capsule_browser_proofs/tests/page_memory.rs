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

//! What a page takes at its peak, counted by the allocator, on the pages
//! the 256 MiB boot row loads from the fetch host (fetch_host.py) and on
//! pages of every shape the engine lays out, against the estimate a page
//! is refused by before it is laid out (mem_room.rs): never short of it.
//! Its own binary, as the count is the whole process's.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};

use capsule_browser_proofs::browser::css::{collect_css, CssCache};
use capsule_browser_proofs::browser::dom::{self, Dom};
use capsule_browser_proofs::browser::fetch::render_response::{render_response, Rendered};
use capsule_browser_proofs::browser::http::response::parse;
use capsule_browser_proofs::browser::layout::boxmodel::{build, layout, BoxDocument};
use capsule_browser_proofs::browser::mem_room::{
    counts, layout_need, page_need, refused, refused_line, BOXES, PAGE_BASE,
};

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

const MIB: u64 = 1 << 20;
/// The browser's heap ceiling (main.rs `BROWSER_HEAP`).
const HEAP: u64 = 96 * MIB;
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

/// What laying out `dom` takes at its peak, from nothing shown.
fn laid(dom: &Dom) -> u64 {
    peak(|| {
        let (mut cache, mut shown) = (None, None);
        relayout(dom, &mut cache, &mut shown, 1);
    })
}

/* The fetch host's pages, as fetch_host.py writes them. */
const PLAIN: &str = "NONOS fetch host: this page came from the test machine.\n";
const LARGE_IMAGE: &str = "<!doctype html><title>Large image</title><img src=\"/large.png\">\n";
const LARGE_PAGE_BYTES: usize = 3_500_000;

fn large_page(bytes: usize) -> String {
    let head = "<!doctype html><title>Large page</title>\n";
    let line = "<p>NONOS fetch host: a line of a large page.</p>\n";
    let mut s = String::from(head);
    s.push_str(&line.repeat((bytes - head.len()) / line.len()));
    s.push_str(&" ".repeat(bytes - s.len()));
    s
}

fn answer(kind: &str, body: &str) -> Vec<u8> {
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    [head.as_bytes(), body.as_bytes()].concat()
}

#[test]
fn the_fetch_hosts_pages_are_shown_or_refused_before_they_outgrow_the_heap() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let source = include_str!("../../../tools/nonos_qemu/fetch_host.py");
    assert!(source.contains(&format!("PAGE = b{PLAIN:?}")));
    assert!(source.contains("LARGE_PAGE_BYTES = 3_500_000"));
    assert!(
        source.contains(r#"b'<!doctype html><title>Large image</title><img src="/large.png">\n'"#)
    );
    /* The test page and the page of the picture are shown, in little. */
    for (kind, body) in [("text/plain", PLAIN), ("text/html", LARGE_IMAGE)] {
        let raw = answer(kind, body);
        let resp = parse(&raw).expect("an answer");
        let took = peak(|| match render_response(&resp, VIEW.0).0 {
            Rendered::Html(d) => {
                let (elements, words) = counts(&d);
                assert!(layout_need(elements, words) < HEAP / 4);
                laid(&d);
            }
            Rendered::Lines(_) => {}
            Rendered::Nothing => panic!("nothing shown"),
        });
        assert!(took < MIB, "{kind}: {took}");
    }
    /* The large page is refused for its size before it is parsed. */
    assert!(page_need(LARGE_PAGE_BYTES) > HEAP);
    /* A part of it its size lets through outgrows the heap when laid out,
     * so it is refused once parsed, in the words the size refusal gives. */
    let part = large_page(1 << 20);
    assert!(page_need(part.len()) < HEAP, "the size check lets it through");
    let d = dom::parse(part.as_bytes());
    let (elements, words) = counts(&d);
    let took = laid(&d);
    assert!(took > HEAP, "it would not fit: {took}");
    let need = layout_need(elements, words);
    assert!(need >= took, "the estimate {need} is short of {took}");
    let said = refused(part.len(), need, HEAP).expect("refused");
    let first = "This page is too large to show on this computer. It is 1.0 MB and needs about ";
    assert!(said.starts_with(first), "{said}");
    assert!(said.ends_with("is free for it. Close other tabs or programs, then reload."));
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

#[test]
fn the_estimate_is_never_short_and_never_far_over() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    for bytes in [32 << 10, 256 << 10] {
        for (shape, html) in shapes(bytes) {
            let d = dom::parse(html.as_bytes());
            let (elements, words) = counts(&d);
            let (took, need) = (laid(&d), layout_need(elements, words));
            assert!(need >= took, "{shape} {bytes}: the estimate {need} is short of {took}");
            if took > 16 * MIB {
                assert!(need <= took * 5 / 2, "{shape} {bytes}: {need} for {took}");
            }
        }
    }
    let src = include_str!("../../capsule_browser/src/browser/layout/boxmodel/collect.rs");
    assert!(src.contains(&format!("const MAX_BOXES: usize = {};", "20_000")) && BOXES == 20_000);
    assert_eq!(PAGE_BASE, 4 * MIB);
}

#[test]
fn a_script_or_a_style_sheet_is_not_counted_as_words() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let d = dom::parse(b"<p>one two</p><script>a b c d</script><style>p { x: y }</style>");
    assert_eq!(counts(&d).1, 2);
}

/* Before, a relayout built the new display list with the one shown still
 * held, and the next page's with the last page's: for the part of the
 * large page, 166 MB at the peak where 120 MB is enough. */
#[test]
fn the_display_list_shown_goes_before_the_next_is_laid_out() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let d = dom::parse(large_page(256 << 10).as_bytes());
    let (mut cache, mut shown) = (None, None);
    relayout(&d, &mut cache, &mut shown, 1);
    let held = peak(|| relayout(&d, &mut cache, &mut shown, 2));
    let let_go = peak(|| {
        shown = None;
        relayout(&d, &mut cache, &mut shown, 3);
    });
    assert!(let_go + 8 * MIB < held, "{let_go} with the list let go, {held} with it held");
    let pass = include_str!("../../capsule_browser/src/browser/event/relayout/pass.rs");
    let gone = pass.find("    state.box_doc = None;\n    let root = build(").expect("let go first");
    assert!(gone < pass.find("state.box_doc = Some(doc);").expect("the new one"));
    let commit = include_str!("../../capsule_browser/src/browser/fetch/commit_doc.rs");
    let weighed = commit.find("if let Some(why) = layout_refused(&dom, resp.body.len()) {");
    let homed = commit.find("state.page_dom = Some(dom);");
    assert!(weighed.expect("weighed") < homed.expect("homed"), "refused before it is laid out");
    let left = commit.find("state.page_dom = None;\n            state.box_doc = None;");
    assert!(left.expect("the page left goes") < weighed.unwrap());
}

/* The 256 MiB boot row opens the fetch host's /dense.html, a page its size
 * lets through and its paragraphs do not: the row waits for this page's
 * own refusal, by what it needs, so the refusal of /large.html before it,
 * for its size, cannot stand in for it. */
#[test]
fn the_boot_row_waits_for_the_dense_pages_own_refusal() {
    /* It parses a page too: its allocations would count in another's. */
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let host = include_str!("../../../tools/nonos_qemu/fetch_host.py");
    assert!(host.contains("DENSE_PAGE_BYTES = 524_288\n"));
    assert!(host.contains("return b\"text/html\", large_page(DENSE_PAGE_BYTES)"));
    let page = large_page(524_288);
    assert!(page_need(page.len()) < 40 * MIB, "read on a machine of 256 MiB");
    let (elements, words) = counts(&dom::parse(page.as_bytes()));
    let need = layout_need(elements, words);
    assert!(need > HEAP, "never laid out in the browser's heap: {need}");
    let line = refused_line("page", need, 0);
    let want = &line[..line.find(',').expect("the need")];
    let steps = include_str!("../boot/low-memory-one-core-no-gpu.steps");
    assert!(steps.contains(&format!("until:{want}:")), "the row waits for {want:?}");
}
