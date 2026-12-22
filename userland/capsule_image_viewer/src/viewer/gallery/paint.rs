extern crate alloc;
use crate::viewer::gallery::layout::{cell_rect, grid, header_h, thumb_h, thumb_w, Grid, HEADER_Y};
use crate::viewer::gallery::state::GalleryState;
use crate::viewer::says::{gallery_next, gallery_note};
use crate::viewer::scale::{draw_nn, Dst, Placement};
use crate::viewer::text;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::derive::mix;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{draw, Rect};

/// Where the header's title starts, the gap after it, and how thick the
/// selected tile's bars are, in logical pixels.
const HEADER_X: u32 = 10;
const TITLE_GAP: u32 = 12;
const SELECTED_BAR: u32 = 2;

/// Paints the gallery, and washes the tile `lit` as hovered when there is one.
pub fn paint_gallery(g: &mut GalleryState, fb: &mut PaintBuffer, lit: Option<usize>) {
    let (w, h, r, s) = (fb.width, fb.height, roles(), scale());
    let ink = r.text.argb();
    fb.fill_rect(0, 0, w, h, r.bg.argb());
    let gr = grid(w);
    let n = g.entries.len();
    if let Some(note) = gallery_note(g.scanned, g.scan_error, n) {
        text::draw(fb, (w / 2).saturating_sub(text::width(note) / 2), h / 2, note, ink);
        if let Some(next) = gallery_next(g.scanned, g.scan_error, n) {
            let (x, y) = ((w / 2).saturating_sub(text::width(next) / 2), h / 2 + text::line());
            text::draw(fb, x, y, next, r.muted.argb());
        }
        return;
    }
    paint_boxes(fb, g, &gr, n);
    blit_thumbs(fb, g, &gr, n);
    if let Some(i) = lit {
        let (x, y, _, _) = cell_rect(i, g.scroll, &gr);
        let at = Rect { x: x.max(0) as u32, y: y.max(0) as u32, w: thumb_w(), h: thumb_h() };
        draw::blend(fb, at, r.hover_wash);
    }
    let (x, y) = (s.px(HEADER_X), s.px(HEADER_Y));
    text::draw(fb, x, y, "Gallery", ink);
    if let Some(trouble) = g.decoder_trouble {
        let x = x + text::width("Gallery") + s.px(TITLE_GAP);
        text::draw(fb, x, y, trouble, r.danger.argb());
    }
}

fn paint_boxes(fb: &mut PaintBuffer, g: &GalleryState, gr: &Grid, n: usize) {
    let (h, r, s) = (fb.height, roles(), scale());
    let (tw, th, bar) = (thumb_w(), thumb_h(), s.px(SELECTED_BAR));
    for i in 0..n {
        let (x, y, _cw, ch) = cell_rect(i, g.scroll, gr);
        if y + ch as i32 <= header_h() as i32 || y >= h as i32 {
            continue;
        }
        let (ux, uy) = (x.max(0) as u32, y.max(0) as u32);
        let e = &g.entries[i];
        let base = if e.failed {
            mix(r.surface.argb(), r.danger.argb(), 40)
        } else if e.thumb.is_none() {
            r.surface.argb()
        } else {
            r.bg.argb()
        };
        fb.fill_rect(ux, uy, tw, th, base);
        if i == g.sel {
            fb.fill_rect(ux, uy, tw, bar, r.accent.argb());
            fb.fill_rect(ux, uy + th - bar, tw, bar, r.accent.argb());
        }
        // Clipped to its tile, so a long name keeps off the next one.
        let mut under = fb.sub(ux, uy + th, tw, ch.saturating_sub(th));
        text::draw(&mut under, 0, 0, label(&e.path), r.text.argb());
    }
}

fn blit_thumbs(fb: &mut PaintBuffer, g: &GalleryState, gr: &Grid, n: usize) {
    let (w, h, stride) = (fb.width, fb.height, fb.stride_words);
    let mut dst = Dst { px: fb.pixels, stride, w, h };
    for i in 0..n {
        let (x, y, _cw, ch) = cell_rect(i, g.scroll, gr);
        if y + ch as i32 <= header_h() as i32 || y >= h as i32 {
            continue;
        }
        if let Some(thumb) = g.entries[i].thumb.as_ref() {
            let (tw, th) = (g.entries[i].tw, g.entries[i].th);
            let ox = x + ((thumb_w() - tw) / 2) as i32;
            let oy = y + ((thumb_h() - th) / 2) as i32;
            draw_nn(&mut dst, thumb, tw, th, &Placement { dx: ox, dy: oy, dw: tw, dh: th });
        }
    }
}

/// The name a tile is labelled with: the path's last part, cut by the tile.
fn label(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
