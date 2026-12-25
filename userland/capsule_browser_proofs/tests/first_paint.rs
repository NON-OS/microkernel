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

//! What the browser does on one core from the Enter that asks for a page
//! to the frame that first shows it, step by step, measured on the host:
//! the answer read, the document built, weighed for the memory it needs,
//! styled, its boxes built and laid out, and drawn where the painter needs
//! no window. For the fetch host's own small pages and for its dense page,
//! which is weighed and refused in words, each a page opened after another.
//! The network's part and the window's are not in it: this is the engine's
//! share, which a machine of one core pays in full. Each step's time is the
//! least of a few runs.
//!
//!   taskset -c 0 cargo test --release --test first_paint -- --ignored --nocapture

use std::time::{Duration, Instant};

use capsule_browser_proofs::browser::css::{collect_css, CssCache};
use capsule_browser_proofs::browser::doc_paint::paint_doc;
use capsule_browser_proofs::browser::fetch::render_error::render_error;
use capsule_browser_proofs::browser::fetch::render_response::{render_response, Rendered};
use capsule_browser_proofs::browser::http::response::parse;
use capsule_browser_proofs::browser::layout::boxmodel::{build, css_px, layout};
use capsule_browser_proofs::browser::mem_room::{counts, layout_need, refused};
use nonos_app_skeleton::PaintBuffer;

const VIEW: (u32, u32) = (1280, 800);
const RUNS: usize = 5;
const HEAP: u64 = 96 << 20;

/* The fetch host's pages, as fetch_host.py writes them. */
const PLAIN: &str = "NONOS fetch host: this page came from the test machine.\n";
const DENSE_PAGE_BYTES: usize = 524_288;

fn large_page(bytes: usize) -> String {
    let head = "<!doctype html><title>Large page</title>\n";
    let line = "<p>NONOS fetch host: a line of a large page.</p>\n";
    let mut s = String::from(head);
    s.push_str(&line.repeat((bytes - head.len()) / line.len()));
    s.push_str(&" ".repeat(bytes - s.len()));
    s
}

/* A small page of the kind a person opens first: a heading, a few
 * paragraphs and a list, with a style sheet of its own. */
fn small_page() -> String {
    let mut s = String::from(
        "<!doctype html><title>Small page</title><style>body{font-family:sans-serif;\
         max-width:40em;margin:2em auto}h1{font-size:2em}li{margin:.2em 0}</style>\
         <h1>A small page</h1>",
    );
    for i in 0..6 {
        s.push_str(&format!(
            "<p>Paragraph {i} of a small page: a few lines of text, a <a href=\"#{i}\">link</a> \
             and <em>a word</em> set apart.</p>"
        ));
    }
    s.push_str("<ul><li>One</li><li>Two</li><li>Three</li></ul>");
    s
}

fn answer(kind: &str, body: &str) -> Vec<u8> {
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    [head.as_bytes(), body.as_bytes()].concat()
}

/// The steps of one page from its answer to its first frame, each timed.
fn steps(raw: &[u8], kept: &mut Option<CssCache>) -> Vec<(&'static str, Duration)> {
    /* The window's frame is there before the Enter. */
    let mut px = vec![0u32; (VIEW.0 * VIEW.1) as usize];
    let mut fb =
        PaintBuffer { pixels: &mut px, stride_words: VIEW.0, width: VIEW.0, height: VIEW.1 };
    let mut out = Vec::new();
    let mut at = Instant::now();
    let mut lap = |name, out: &mut Vec<(&'static str, Duration)>| {
        let now = Instant::now();
        out.push((name, now - at));
        at = now;
    };
    let resp = parse(raw).expect("an answer");
    lap("answer read", &mut out);
    let (rendered, _) = render_response(&resp, css_px(VIEW.0 as i32) as u32);
    lap("document built", &mut out);
    match rendered {
        Rendered::Html(dom) => {
            /* As mem_room.rs layout_refused weighs it, against the heap a
             * machine of 256 MiB gives the browser. */
            let (elements, words) = counts(&dom);
            let why = refused(resp.body.len(), layout_need(elements, words), HEAP);
            lap("weighed", &mut out);
            if let Some(why) = why {
                drop(dom);
                lap("page let go", &mut out);
                let doc = render_error(&why, css_px(VIEW.0 as i32) as u32);
                paint_doc(Some(&doc), "", 0, &mut fb);
                lap("refusal drawn", &mut out);
                return out;
            }
            /* What the page before left, as fetch/nav/teardown.rs leaves it. */
            let mut cache = kept.take().map(CssCache::for_next_page);
            let mut css = || collect_css(&dom);
            let _ = CssCache::restyle(&mut cache, &dom, &mut css, VIEW, (1, 1), (false, None));
            lap("styled", &mut out);
            let s = cache.as_ref().and_then(CssCache::styled).expect("styled");
            let root =
                build(&dom, &s.styles, &s.bg_images, &s.svg_paint, &s.grids, &s.pseudos, &|_| None);
            lap("boxes built", &mut out);
            let doc = layout(&root, VIEW);
            lap("laid out", &mut out);
            assert!(!doc.frags.is_empty());
            *kept = cache;
        }
        Rendered::Lines(doc) => {
            paint_doc(Some(&doc), "", 0, &mut fb);
            lap("lines drawn", &mut out);
        }
        Rendered::Nothing => panic!("nothing shown"),
    }
    out
}

/// The least time of each step over `RUNS` runs, and their sum: each run
/// a page after another, as a window opens one after the last.
fn least(raw: &[u8]) -> (Vec<(&'static str, Duration)>, Duration) {
    let mut kept = None;
    let _ = steps(raw, &mut kept);
    let mut best = steps(raw, &mut kept);
    for _ in 1..RUNS {
        for (b, (_, d)) in best.iter_mut().zip(steps(raw, &mut kept)) {
            b.1 = b.1.min(d);
        }
    }
    let total = best.iter().map(|s| s.1).sum();
    (best, total)
}

#[test]
#[ignore]
fn time_from_enter_to_first_paint() {
    let pages = [
        ("/ (text)", answer("text/plain", PLAIN)),
        ("small page", answer("text/html", &small_page())),
        ("/dense.html", answer("text/html", &large_page(DENSE_PAGE_BYTES))),
    ];
    for (name, raw) in &pages {
        let (steps, total) = least(raw);
        println!("{name}: {:.2} ms", total.as_secs_f64() * 1e3);
        for (step, d) in steps {
            println!("    {step:<16} {:>9.3} ms", d.as_secs_f64() * 1e3);
        }
    }
}
