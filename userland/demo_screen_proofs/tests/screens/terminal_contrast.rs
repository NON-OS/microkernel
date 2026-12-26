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

//! The Terminal at the largest text size and in high contrast: the Text
//! size of Settings at its largest, the Terminal's own text made as large
//! as it goes (Ctrl and + to the end), and the high-contrast theme. Painted
//! with the toolkit watching its text (toolkit text/watch.rs), no run is
//! laid short, cut or drawn past its clip, the window's title and footer
//! included; the prompt draws its place and its mark before the line; and
//! the cursor block shows at 3:1 or more against what it sits on. The
//! prompt and the cursor are held to the pictures in tests/goldens.

use demo_screen_proofs::term::theme::choice::{resolve, SYSTEM};
use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{App, InputEvent, InputKind, KEY_BACKSPACE, KEY_ENTER, MOD_CTRL};
use nonos_libc::show;
use nonos_toolkit::text::watch;
use nonos_toolkit::theme::contrast::luminance;
use nonos_toolkit::theme::{store, theme_of};
use nonos_toolkit::ttf::text_scale;

use super::frame::shoot;
use super::golden::check;
use super::modes::DRIVERS;
use super::png_file::save;
use super::shot::Shot;

/// Ctrl and = makes the text one size larger; the Terminal has six.
const ZOOM_IN: u32 = 0x3D;
const SIZES: usize = 6;
/// The largest Text size Settings offers.
const LARGEST: u8 = 7;

fn key(code: u32, flags: u16) -> InputEvent {
    InputEvent {
        kind: InputKind::KeyDown,
        flags,
        code,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    }
}

fn press(term: &mut Terminal, code: u32, flags: u16) {
    term.on_event(key(code, flags));
    (0..4).for_each(|_| _ = term.on_tick());
}

fn typed(term: &mut Terminal, text: &[u8]) {
    text.iter().for_each(|&c| press(term, u32::from(c), 0));
}

/// The Terminal at `w` x `h` with its text as large as it goes, after a
/// command whose line is longer than the window, another, and a line being
/// typed; and
/// what the toolkit saw cut while the frame was drawn.
fn drawn(w: u32, h: u32) -> (Shot, Vec<String>) {
    show(w, h, DRIVERS[0]);
    let mut term = Terminal::new();
    // A key typed in the street steps into the shell; the line is left empty.
    press(&mut term, u32::from(b'x'), 0);
    press(&mut term, KEY_BACKSPACE, 0);
    (0..SIZES).for_each(|_| press(&mut term, ZOOM_IN, MOD_CTRL));
    typed(&mut term, b"echo the words of a line longer than the window is wide wrap");
    press(&mut term, KEY_ENTER, 0);
    typed(&mut term, b"pwd");
    press(&mut term, KEY_ENTER, 0);
    typed(&mut term, b"ls");
    let _ = watch::take();
    let shot = shoot(&mut term, w, h);
    let cut = watch::take().into_iter().map(|(k, t)| format!("{k:?} {t:?}")).collect();
    save(&format!("terminal-contrast-{w}x{h}"), &shot.pixels, shot.at.width);
    (Shot { w: shot.at.width, h: shot.at.height, px: shot.pixels }, cut)
}

/// The contrast of two colours, in tenths, as WCAG counts it.
fn tenths(a: u32, b: u32) -> u32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = (la.max(lb), la.min(lb));
    // Full white is 655_350_000 (contrast.rs), so 0.05 of it is 32_767_500.
    ((u64::from(hi) + 32_767_500) * 10 / (u64::from(lo) + 32_767_500)) as u32
}

/// The cursor block: the lowest box at least `min` pixels wide and tall,
/// filled with `ink` alone, as (x, y, width, height).
fn block(s: &Shot, ink: u32, min: u32) -> Option<(u32, u32, u32, u32)> {
    let at = |x: u32, y: u32| s.px[(y * s.w + x) as usize] & 0xFF_FFFF == ink & 0xFF_FFFF;
    let mut found = None;
    for y in 0..s.h {
        let mut x = 0;
        while x < s.w {
            if !at(x, y) || (y > 0 && at(x, y - 1)) || (x > 0 && at(x - 1, y)) {
                x += 1;
                continue;
            }
            let wide = (x..s.w).take_while(|&i| at(i, y)).count() as u32;
            let tall = (y..s.h).take_while(|&j| (x..x + wide).all(|i| at(i, j))).count() as u32;
            if wide >= min && tall >= min {
                found = Some((x, y, wide, tall));
            }
            x += wide.max(1);
        }
    }
    found
}

/// Whether any pixel of `ink` lies in columns `x0..x1` of rows `y0..y1`.
fn inked(s: &Shot, ink: u32, (x0, x1): (u32, u32), (y0, y1): (u32, u32)) -> bool {
    (y0..y1).any(|y| (x0..x1).any(|x| s.px[(y * s.w + x) as usize] & 0xFF_FFFF == ink & 0xFF_FFFF))
}

/// Columns `x` and rows `y` of `shot`.
fn crop(shot: &Shot, x: (u32, u32), y: (u32, u32)) -> Shot {
    let mut px = Vec::with_capacity(((x.1 - x.0) * (y.1 - y.0)) as usize);
    for row in y.0..y.1 {
        let at = (shot.w * row) as usize;
        px.extend_from_slice(&shot.px[at + x.0 as usize..at + x.1 as usize]);
    }
    Shot { w: x.1 - x.0, h: y.1 - y.0, px }
}

/// Puts the theme and the text size back as every other test draws them,
/// also when a check here fails: they are the process's, and the tests
/// after this one would otherwise draw in high contrast at the largest size.
struct Restore;

impl Drop for Restore {
    fn drop(&mut self) {
        store::replace(theme_of(0, false));
        text_scale::set_steps(1);
    }
}

#[test]
fn the_terminal_reads_whole_at_the_largest_size_in_high_contrast() {
    let _alone = super::frame::alone();
    const { assert!(watch::WATCHING, "the toolkit is built watching its text") };
    // Dropped before the lock, so the next test finds them back.
    let _restore = Restore;
    store::replace(theme_of(0, true));
    text_scale::set_steps(LARGEST);
    let t = resolve(SYSTEM).0;
    let mut said = Vec::new();
    for (w, h, name) in [
        (1920, 1080, "terminal_contrast_largest_1920x1080"),
        (1024, 768, "terminal_contrast_largest_1024x768"),
    ] {
        let (shot, cut) = drawn(w, h);
        said.extend(cut.into_iter().map(|c| format!("{w}x{h}: {c}")));
        // The cursor: a block of the accent, whole on the window, that
        // stands out from the bar it sits on.
        let (x, y, bw, bh) = block(&shot, t.accent, 8).expect("a cursor block is drawn");
        assert!(x + bw < shot.w && y + bh < shot.h, "{w}x{h}: the cursor runs off at {x},{y}");
        let under = shot.px[(y * shot.w + x + bw + 2) as usize];
        let ratio = tenths(t.accent, under);
        assert!(ratio >= 30, "{w}x{h}: the cursor stands at {ratio} tenths to 1 on {under:08x}");
        // The prompt: the place and the mark, on the cursor's row, before it.
        let line = (y, y + bh);
        assert!(inked(&shot, t.path, (0, x), line), "{w}x{h}: no place in the prompt");
        assert!(inked(&shot, t.accent, (0, x.saturating_sub(2)), line), "{w}x{h}: no mark");
        std::println!("{w}x{h}: the cursor {bw}x{bh} at {x},{y}, {ratio} tenths to 1");
        // The line printed last and the line being typed, from the window's
        // edge to past the cursor: the prompt and the cursor as drawn.
        let rows = (y.saturating_sub(bh * 2), (y + bh * 2).min(shot.h));
        check(&super::frame::lane(name), &crop(&shot, (0, (x + bw * 4).min(shot.w)), rows));
    }
    assert!(said.is_empty(), "{} runs cut:\n{}", said.len(), said.join("\n"));
}
