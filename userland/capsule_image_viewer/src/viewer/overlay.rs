extern crate alloc;
use crate::viewer::caption::{interval_label, size_line, zoom_percent, KEYMAP};
use crate::viewer::state::ViewerState;
use crate::viewer::text;
use crate::viewer::viewport::FitMode;
use alloc::format;
use alloc::string::String;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;

/// The gap between the two panels and how far the slideshow line keeps
/// from the right edge, in logical pixels.
const PANEL_GAP: u32 = 4;
const EDGE: u32 = 8;

fn basename(path: &str) -> &str {
    match path.rfind('/') {
        Some(i) => &path[i + 1..],
        None => path,
    }
}

fn ext_upper(path: &str) -> String {
    match path.rfind('.') {
        Some(i) => path[i + 1..].to_ascii_uppercase(),
        None => String::new(),
    }
}

fn mode_name(mode: FitMode) -> &'static str {
    match mode {
        FitMode::Fit => "FIT",
        FitMode::Actual => "ACTUAL",
        FitMode::Fill => "FILL",
    }
}

/// The info panel's three lines: the file, its size, and where it is.
fn info_lines(st: &ViewerState) -> [String; 3] {
    let path = st.dir.get(st.idx).map(|p| p.as_str());
    let dims = st.img.as_ref().map(|i| (i.w, i.h));
    let fmt = path.map(ext_upper).unwrap_or_default();
    let (iw, ih) = dims.unwrap_or((0, 0));
    let pct = zoom_percent(st.fit_mode, iw, ih, st.view_w, st.view_h, st.view.zoom);
    [
        String::from(path.map(basename).unwrap_or("(no image)")),
        size_line(dims, &fmt, st.file_size),
        format!("{}/{}  {}%  {}", st.idx + 1, st.dir.len(), pct, mode_name(st.fit_mode)),
    ]
}

/// A scrim at `top` holding `lines`, one to a row.
fn panel(fb: &mut PaintBuffer, top: u32, lines: &[String]) {
    let (r, s) = (roles(), scale());
    let widest = lines.iter().map(|l| text::width(l)).max().unwrap_or(0);
    let h = text::panel_h(lines.len() as u32);
    fb.blend_rect(0, top, text::panel_w(widest), h, r.scrim.argb());
    for (i, l) in lines.iter().enumerate() {
        text::draw(fb, s.px(text::INSET_X), text::line_y(top, i as u32), l, r.text.argb());
    }
}

pub fn draw_info(fb: &mut PaintBuffer, st: &ViewerState) {
    if st.info_visible {
        panel(fb, 0, &info_lines(st));
    }
}

/// Below the info panel when both are open, so neither covers the other.
pub fn draw_help(fb: &mut PaintBuffer, st: &ViewerState) {
    if !st.help_visible {
        return;
    }
    let top = if st.info_visible { text::panel_h(3) + scale().px(PANEL_GAP) } else { 0 };
    let rows: alloc::vec::Vec<String> =
        KEYMAP.iter().map(|(keys, action)| format!("{}  {}", keys, action)).collect();
    panel(fb, top, &rows);
}

pub fn draw_slideshow(fb: &mut PaintBuffer, st: &ViewerState) {
    if !st.slideshow_on {
        return;
    }
    let line = format!("> {}", interval_label(st.interval_ms));
    let s = scale();
    let x = fb.width.saturating_sub(text::width(&line) + s.px(EDGE));
    text::draw(fb, x, s.px(text::INSET_Y), &line, roles().text.argb());
}
