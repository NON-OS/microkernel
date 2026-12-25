// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! The next page takes the user-agent sheet its window already parsed, and
//! nothing else of the page before: styled after a page with sheets and
//! scripts of its own, a page is laid out to the pixel as it is with no
//! cache at all, with every <noscript> input, and the next restyle always
//! computes its styles afresh.

use crate::browser::css::{collect_css, CssCache};
use crate::browser::dom::{self, Dom};
use crate::browser::layout::boxmodel::{build, layout};

const VIEW: (u32, u32) = (1280, 800);
const BEFORE: &str = "<!doctype html><style>p{margin:50px;color:red}h1{font-size:9em}\
    @media (min-width: 100px){body{padding:30px}}</style><h1>Before</h1><p>a page</p>\
    <noscript><p>no script</p></noscript>";
const NEXT: &str = "<!doctype html><title>Next</title><h1>Next</h1><p>Two lines of a page \
    that has no style sheet of its own.</p><ul><li>one</li></ul><noscript><p>shown?</p></noscript>\
    <table><tr><td>a cell</td></tr></table><button>Go</button>";

/// Where each box of `dom` lands, styled through `cache` with `js`.
fn laid(dom: &Dom, cache: &mut Option<CssCache>, js: (bool, Option<bool>)) -> Vec<[i32; 5]> {
    let mut css = || collect_css(dom);
    let text = CssCache::restyle(cache, dom, &mut css, VIEW, (1, 1), js);
    assert!(text.is_some(), "styles computed, not kept");
    let s = cache.as_ref().and_then(CssCache::styled).expect("styled");
    let root = build(dom, &s.styles, &s.bg_images, &s.svg_paint, &s.grids, &s.pseudos, &|_| None);
    layout(&root, VIEW).frags.iter().map(|f| [f.node as i32, f.x, f.y, f.w, f.h]).collect()
}

/// The cache a window holds after `html`, as the next page takes it.
fn after(html: &str, js: (bool, Option<bool>)) -> Option<CssCache> {
    let mut cache = None;
    laid(&dom::parse(html.as_bytes()), &mut cache, js);
    cache.map(CssCache::for_next_page)
}

#[test]
fn a_page_after_another_is_laid_out_as_with_no_cache() {
    let next = dom::parse(NEXT.as_bytes());
    for js in [(true, None), (false, None), (true, Some(false)), (true, Some(true))] {
        let fresh = laid(&next, &mut None, js);
        for before in [(true, None), (false, None), (true, Some(false))] {
            let carried = laid(&next, &mut after(BEFORE, before), js);
            assert_eq!(carried, fresh, "{js:?} after {before:?}");
        }
    }
}

#[test]
fn the_page_before_leaves_nothing_but_the_user_agent_sheet() {
    /* Laid out at a fingerprint: the next page is never told its layout
     * would be the same. */
    let mut cache = None;
    laid(&dom::parse(BEFORE.as_bytes()), &mut cache, (true, None));
    let mut c = cache.unwrap();
    assert!(c.relaid(7, VIEW) && !c.relaid(7, VIEW));
    assert!(c.for_next_page().relaid(7, VIEW), "nothing of its layout is carried");
    let mut seed = after(BEFORE, (true, None));
    let c = seed.as_ref().unwrap();
    assert_eq!(c.state_mask(), 0, "no page rule is carried");
    assert!(c.styled().is_none(), "no styles are carried");
    /* The same page again computes again: the key matches no text. */
    laid(&dom::parse(BEFORE.as_bytes()), &mut seed, (true, None));
    let empty = dom::parse(b"");
    laid(&empty, &mut after(BEFORE, (true, None)), (true, None));
}

#[test]
fn a_navigation_hands_the_next_page_only_the_user_agent_sheet() {
    let teardown = include_str!("../../capsule_browser/src/browser/fetch/nav/teardown.rs");
    assert!(
        teardown.contains("state.css_cache = state.css_cache.take().map(CssCache::for_next_page);")
    );
    assert!(!teardown.contains("state.css_cache = None;"));
}
