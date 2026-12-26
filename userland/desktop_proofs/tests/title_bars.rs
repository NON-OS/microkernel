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

//! Every window title whole in its title bar: the title of each program
//! that declares one, read from its manifest in the tree, fits the room the
//! title bar leaves it (toolkit decorations/title.rs, the room before the
//! controls) in the window its manifest asks for, at every text
//! size and at each scale the shell draws at, 1024x768 and up. A title too
//! wide would be cut with `…`. Then each title bar is drawn, focused and not,
//! on the 1024x768 scale and the others, at the usual Text size and the
//! largest, in the first theme and in high contrast, with the toolkit
//! watching its text (toolkit text/watch.rs): a title cut there fails, named.
//! Its own binary, so the text size and the theme it sets race no other test.

use std::fs;
use std::path::{Path, PathBuf};

use nonos_toolkit::decorations::{
    content_rect_at, controls_left_at, frame_rect_at, scaled, scaled_px, ACCESSORY_INSET,
    TITLE_INSET, TITLE_PX,
};
use nonos_toolkit::decorations::{draw_frame_at, DecorationHit, FrameState};
use nonos_toolkit::paint::{measure_ttf, PaintBuffer};
use nonos_toolkit::text::watch;
use nonos_toolkit::theme::{store, theme_of};
use nonos_toolkit::ttf::text_scale::{set_steps, step_count};

/// Where the programs are, as the clean build is handed them.
const PROGRAMS: &str = "userland/capsule_*/src";

/// The source files of the programs, under userland/, but the proofs.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if !name.ends_with("_proofs") && !matches!(name, "tests" | "fuzz" | "target") {
                sources(&p, out);
            }
        } else if name.ends_with(".rs") {
            out.push(p);
        }
    }
}

/// The text between `open` and the next quote, after each `open` in `t`.
fn quoted<'a>(t: &'a str, open: &str) -> Vec<&'a str> {
    t.match_indices(open).filter_map(|(i, _)| t[i + open.len()..].split('"').next()).collect()
}

/// The width a manifest names, from the first of `texts` that binds it: a
/// number, `const NAME: u32 = N`, or `NAME.0` of `const NAME: (u32, u32) =
/// (W, H)`.
fn width_of(value: &str, texts: &[&String]) -> Option<u32> {
    if let Ok(w) = value.parse() {
        return Some(w);
    }
    let digits = |s: &str| s.trim().chars().take_while(|c| c.is_ascii_digit()).collect::<String>();
    let (name, pair) = match value.strip_suffix(".0") {
        Some(name) => (name, true),
        None => (value, false),
    };
    texts.iter().find_map(|t| {
        if pair {
            let open = format!("const {name}: (u32, u32) = ");
            let at = t.find(&open)? + open.len();
            let rest = t[at..].trim_start();
            // `window_for(W, H)` sizes the window round content W wide.
            let inner = rest.strip_prefix("window_for(").or_else(|| rest.strip_prefix('('))?;
            let first = inner.split(',').next()?.trim();
            match first.parse() {
                Ok(w) => Some(w),
                Err(_) => width_of(first, texts),
            }
        } else {
            let open = format!("const {name}: u32 = ");
            let at = t.find(&open)? + open.len();
            digits(&t[at..]).parse().ok()
        }
    })
}

/// A title as a manifest gives it: `b"…"`, `"…".as_bytes()`, or a name
/// bound to `b"…"` in the same program.
fn title_of(value: &str, texts: &[&String]) -> Option<String> {
    let v = value.trim().trim_start_matches('b');
    if let Some(rest) = v.strip_prefix('"') {
        return rest.split('"').next().map(String::from);
    }
    let open = format!("const {}: &[u8] = b\"", v.trim());
    texts.iter().find_map(|t| quoted(t, &open).first().map(|s| s.to_string()))
}

/// Every window title the programs' manifests give, each with the width of
/// the window it heads: the `title` and `width` of each `AppManifest { }`
/// block, a name resolved through the constants of the same program.
fn titles_and_widths() -> Vec<(String, u32)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut by_program: Vec<(PathBuf, Vec<(String, String)>)> = Vec::new();
    let mut files = Vec::new();
    sources(&root, &mut files);
    for f in files {
        let Ok(t) = fs::read_to_string(&f) else { continue };
        let program = f.strip_prefix(&root).ok().and_then(|p| p.iter().next()).map(PathBuf::from);
        let Some(program) = program else { continue };
        let stem = f.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
        match by_program.iter_mut().find(|(p, _)| *p == program) {
            Some((_, texts)) => texts.push((stem, t)),
            None => by_program.push((program, vec![(stem, t)])),
        }
    }
    let mut out = Vec::new();
    for (_, texts) in &by_program {
        for t in texts {
            let (_, text) = t;
            // The manifest's own file first, then the files its `use`
            // lines name, then the rest of its program.
            let named: Vec<&str> =
                t.1.lines()
                    .filter_map(|l| l.trim().strip_prefix("use super::"))
                    .filter_map(|l| l.split("::").next())
                    .collect();
            let mut near: Vec<&String> = vec![&t.1];
            near.extend(texts.iter().filter(|o| named.contains(&o.0.as_str())).map(|o| &o.1));
            near.extend(texts.iter().filter(|o| !core::ptr::eq(*o, t)).map(|o| &o.1));
            for (at, _) in text.match_indices("AppManifest {") {
                let block = text[at..].split('}').next().unwrap_or("");
                let field = |name: &str| {
                    let open = format!("{name}: ");
                    let from = block.find(&open)? + open.len();
                    Some(block[from..].split(',').next()?.trim().to_string())
                };
                let (Some(title), Some(width)) = (field("title"), field("width")) else { continue };
                let title = title.trim_end_matches(".as_bytes()");
                let (Some(title), Some(width)) = (title_of(title, &near), width_of(&width, &near))
                else {
                    continue;
                };
                out.push((title, width));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The room the title has in a window whose content is `content` wide, as
/// decorations/title.rs leaves it: from its inset to the controls.
fn room(content: u32, quarters: u32) -> u32 {
    let w = content + (1000 - content_rect_at(1000, 1000, false, quarters).w);
    let h = 600;
    let x = frame_rect_at(w, h, false, quarters).x + scaled(TITLE_INSET, quarters);
    let end = controls_left_at(w, h, false, quarters);
    end.saturating_sub(scaled(ACCESSORY_INSET, quarters)).saturating_sub(x)
}

/// One test at a time: the text size and the theme are the process's.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn one() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn every_window_title_is_whole_in_its_window_at_every_text_size() {
    let _one = one();
    let titles = titles_and_widths();
    assert!(titles.len() >= 20, "the manifests of {PROGRAMS}: {titles:?}");
    for name in ["City", "Calculator", "NØNOS Settings"] {
        assert!(titles.iter().any(|(t, _)| t == name), "{name} not read: {titles:?}");
    }
    for quarters in [4, 5, 6, 8] {
        for steps in 0..step_count() {
            set_steps(steps);
            for (t, w) in &titles {
                let room = room(w * quarters / 4, quarters);
                let wide = measure_ttf(t, scaled_px(TITLE_PX, quarters)).max(0) as u32;
                assert!(
                    wide <= room,
                    "{t:?} {w} wide at {quarters}/4, size {steps}: {wide} in {room}"
                );
            }
        }
    }
    set_steps(1);
}

#[test]
fn every_title_bar_drawn_in_high_contrast_at_the_largest_size_cuts_nothing() {
    let _one = one();
    const { assert!(watch::WATCHING, "the toolkit is built watching its text") };
    let titles = titles_and_widths();
    let largest = step_count() - 1;
    let mut cut = Vec::new();
    let mut drawn = 0;
    for high in [false, true] {
        store::replace(theme_of(0, high));
        for quarters in [4, 5, 6, 8] {
            for steps in [1, largest] {
                set_steps(steps);
                for (t, w) in &titles {
                    let content = w * quarters / 4;
                    let fw = content + (1000 - content_rect_at(1000, 1000, false, quarters).w);
                    // On 1024x768 a window opens no wider than the runner's cap of it.
                    let fw = if quarters == 4 { fw.min(1024 * 88 / 100) } else { fw };
                    let fh = 200 * quarters / 4;
                    let mut px = vec![0u32; (fw * fh) as usize];
                    let fb = &mut PaintBuffer {
                        pixels: &mut px,
                        stride_words: fw,
                        width: fw,
                        height: fh,
                    };
                    for focused in [true, false] {
                        let _ = watch::take();
                        let state = FrameState { hover: DecorationHit::None, focused };
                        draw_frame_at(fb, false, t.as_bytes(), state, 0, quarters);
                        drawn += 1;
                        for (k, text) in watch::take() {
                            cut.push(format!(
                                "{t:?} at {quarters}/4, size {steps}, high {high}: {k:?} {text:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    store::replace(theme_of(0, false));
    set_steps(1);
    assert!(drawn >= 600, "only {drawn} title bars drawn");
    assert!(cut.is_empty(), "{} cut:\n{}", cut.len(), cut.join("\n"));
}
