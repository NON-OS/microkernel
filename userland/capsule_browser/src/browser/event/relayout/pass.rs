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

use crate::browser::css::style_facts::facts_of;
use crate::browser::css::{collect_css, CssCache};
use crate::browser::layout::boxmodel::{build, doc_to_device, layout, page_q};
use crate::browser::state::State;

/* One relayout. QuickJS is on when the page has an engine; whether its
 * scripts threw is not known, as nonos_qjs returns an exception's message
 * and a result alike as text, so the <noscript> policy gets None and
 * judges a failed page by what it left: no body text outside it. */
pub(super) fn run(state: &mut State) -> bool {
    let (viewport, q) = (state.css_viewport(), page_q());
    /* A page shown with no display list (a reload of the same document
     * while its sheets load) lays out whatever the fingerprint says. */
    let force = state.box_doc.is_none();
    let Some(dom) = state.page_dom.as_ref() else { return false };
    let print = super::print::print(state, dom);
    let (js, measured) = ((state.engine.is_some(), None), super::measure::measure(state));
    let page_css = &state.page_css;
    let mut css = || {
        let mut t = collect_css(dom);
        t.push_str(page_css);
        t
    };
    let text = CssCache::restyle(&mut state.css_cache, dom, &mut css, viewport, print, js);
    let Some(cache) = state.css_cache.as_mut() else { return false };
    let relaid = cache.relaid(laid_key(print.0 ^ measured, q), viewport);
    let Some(s) = cache.styled().filter(|_| force || relaid || text.is_some()) else {
        return false;
    };
    if let Some(t) = text.as_deref() {
        super::fonts::queue_faces(
            &mut state.font_seen,
            &mut state.font_queue,
            state.base.as_ref(),
            t,
        );
    }
    /* A natural size is known once the raster, keyed by URL, decoded. */
    let (images, base) = (&state.images, state.base.as_ref());
    let natural = |src: &str| images.natural_for(base, src);
    /* The display list shown is replaced whole: let it go before the new
     * one is built, so a page is never laid out twice over in memory. */
    state.box_doc = None;
    let root = build(dom, &s.styles, &s.bg_images, &s.svg_paint, &s.grids, &s.pseudos, &natural);
    let mut doc = layout(&root, viewport);
    drop(root);
    /* The rectangles just produced are what a script gets when it
     * measures an element, so a read after a layout sees this one; and
     * the styles it was made from are what getComputedStyle reads. */
    if let Some(dom) = state.page_dom.as_mut() {
        dom.record_rects(doc.frags.iter().map(|f| (f.node, f.x, f.y, f.w, f.h)));
        dom.record_facts(|id| facts_of(&s.styles[id]));
        dom.viewport = viewport;
        dom.content_h = doc.content_h;
    }
    doc_to_device(&mut doc, q);
    state.box_doc = Some(doc);
    super::settle::settle(state, q);
    /* The layout's own unsized images and inline faces are its measures. */
    let measured = super::measure::measure(state);
    if let Some(c) = state.css_cache.as_mut() {
        c.relaid(laid_key(print.0 ^ measured, q), viewport);
    }
    crate::browser::image::enqueue_from_doc(state);
    true
}

/* The relayout key: the page's fingerprint and the scale it was carried
 * into device px at, so a display scale or text size change lays out
 * again. */
fn laid_key(print: u64, q: u32) -> u64 {
    print ^ (q as u64).rotate_right(8)
}
