use crate::viewer::nav::arrow_box;
use crate::viewer::overlay;
use crate::viewer::scale::{draw_bilinear, draw_nn, Dst};
use crate::viewer::state::ViewerState;
use crate::viewer::target::{controls, Target};
use crate::viewer::text;
use crate::viewer::viewport::{clamp_pan_mode, place_mode, FitMode};
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::icons::IconId;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{draw, Button, Kind};

/// The status line's inset from the left edge and how far its line keeps
/// above the bottom edge, in logical pixels.
const STATUS_X: u32 = 8;
const STATUS_RISE: u32 = 6;

pub fn paint(st: &mut ViewerState, fb: &mut PaintBuffer) {
    st.view_w = fb.width;
    st.view_h = fb.height;
    fb.fill_rect(0, 0, fb.width, fb.height, roles().bg.argb());
    if let Some(img) = st.img.as_ref() {
        clamp_pan_mode(&mut st.view, st.fit_mode, img.w, img.h, fb.width, fb.height);
        let p = place_mode(st.fit_mode, img.w, img.h, fb.width, fb.height, &st.view);
        let (w, h, stride) = (fb.width, fb.height, fb.stride_words);
        let mut dst = Dst { px: fb.pixels, stride, w, h };
        if st.fit_mode == FitMode::Actual && st.view.zoom == 1.0 {
            draw_nn(&mut dst, &img.px, img.w, img.h, &p);
        } else {
            draw_bilinear(&mut dst, &img.px, img.w, img.h, &p);
        }
    }
    if !st.status.is_empty() {
        let (s, ink) = (scale(), roles().text.argb());
        let y = fb.height.saturating_sub(text::line() + s.px(STATUS_RISE));
        text::draw(fb, s.px(STATUS_X), y, &st.status, ink);
    }
    overlay::draw_info(fb, st);
    overlay::draw_help(fb, st);
    overlay::draw_slideshow(fb, st);
    paint_nav(fb, st);
}

/// Draws prev and next as `Secondary` button bodies, whose opaque fill reads
/// over any picture, each with its chevron icon in the label's ink, centred
/// where `arrow_box` puts it.
fn paint_nav(fb: &mut PaintBuffer, st: &ViewerState) {
    let (shown, ink) = (st.shown(), roles().text);
    for (t, at) in controls(&shown) {
        Button::new("").kind(Kind::Secondary).state(st.hover.look(&shown, t)).draw(fb, at);
        let id = if t == Target::Prev { IconId::ChevronLeft } else { IconId::ChevronRight };
        let (x, y, side) = arrow_box(at);
        draw::icon(fb, id, x, y, side, ink);
    }
}
