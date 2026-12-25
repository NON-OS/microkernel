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

//! The Downloads page at the largest text size: every extension tile is
//! as wide as its label at that size, so four letters stay inside it, and
//! the page against its golden, one saved, one cut off and one of each
//! cause a person can act on, each saying why it was not saved and what
//! to do, and the band on a boot that keeps nothing. Its own binary, so
//! the scale and the text size race no other test. SETUP_GOLDEN=update
//! refreshes the frames.

#[path = "../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use capsule_browser_proofs::browser::pages::body::draw;
use capsule_browser_proofs::browser::pages::cells::{px, TILE, WIDE_TILE};
use capsule_browser_proofs::browser::pages::downloads::tile_w;
use capsule_browser_proofs::browser::pages::header::downloads_note;
use capsule_browser_proofs::browser::shell::dl_words::{cut_off, BACKLOG, OFFLINE, TOO_LARGE};
use capsule_browser_proofs::browser::shell::downloads::{push, push_failed};
use capsule_browser_proofs::browser::shell::types::{DlState, Kept};
use capsule_browser_proofs::browser::shell::{Page, Shell};
use capsule_browser_proofs::browser::ui::list_geom::ListGeom;
use nonos_app_skeleton::{measure_ttf, PaintBuffer};
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::widgets::Controls;

use golden::check;
use shot::Shot;

fn exts() -> impl Iterator<Item = String> {
    ["ZIP", "WEBM", "PDF"].into_iter().map(String::from)
}

#[test]
fn the_downloads_page_reads_whole_at_the_largest_text_size() {
    set_scale(4);
    text_scale::set_steps(1);
    assert_eq!(tile_w(exts()), px(WIDE_TILE), "the tiles keep their width at 1x text");
    text_scale::set_steps(text_scale::step_count() - 1);
    let body = scale().font(TextRole::Body.px());
    let need = measure_ttf("WEBM", body) + px(TILE) / 4;
    assert!(need > px(WIDE_TILE), "four letters outgrow the tile at the largest size");
    assert_eq!(tile_w(exts()), need, "every tile takes the widest label's width");
    let mut s = Shell { page: Page::Downloads, ..Shell::default() };
    let l = &mut s.downloads;
    push(l, "https://files.example/report.pdf", 812 * 1024, 0, DlState::Saved);
    l[0].kept = Kept::Disk;
    push(l, "https://files.example/photo.jpg", 96 * 1024, 6, DlState::Saved);
    l[1].kept = Kept::ThisBoot;
    push_failed(l, "https://files.example/disk.img", 2 << 20, 1, "no space left");
    push_failed(l, "https://files.example/big.iso", 9 << 20, 2, TOO_LARGE);
    push_failed(l, "https://files.example/notes.txt", 4096, 3, OFFLINE);
    push_failed(l, "https://files.example/song.ogg", 1 << 20, 4, BACKLOG);
    let cut = cut_off(1536 << 10, Some(3 << 20));
    push_failed(l, "https://files.example/talk.webm", 1536 << 10, 5, &cut);
    let (w, h) = (1280u32, 720u32);
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    draw(&s, &ListGeom::new(w as i32, h as i32, 0), 0, &mut fb, &mut Controls::new());
    check("downloads_largest_text", &Shot { w, h, px });
    /* On a boot that keeps nothing the band says downloads go at power off,
     * whole at this size; a boot that would not say is not told so. */
    assert_eq!(downloads_note(Some(true)), downloads_note(None));
    assert!(downloads_note(Some(false)).contains("power off"));
    s.keeping = Some(false);
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    draw(&s, &ListGeom::new(w as i32, h as i32, 0), 0, &mut fb, &mut Controls::new());
    let band = 170u32;
    px.truncate((w * band) as usize);
    check("downloads_amnesic_band", &Shot { w, h: band, px });
    text_scale::set_steps(1);
}
