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

//! The address bar against a look-alike address, at 1x and 2x: a host in
//! doubt is shown spelled out, with words that say why while the reader
//! is not typing there, and the frame of a look-alike host matches its
//! golden. A page's title is drawn only in the tab strip, cut to its own
//! tab however long or however turned. Its own binary, so the scale races
//! no other test. SETUP_GOLDEN=update refreshes the frame.

#[path = "../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use std::sync::{Mutex, MutexGuard, PoisonError};

use capsule_browser_proofs::browser::omnibox::LineEdit;
use capsule_browser_proofs::browser::shell::host_shown::{url_shown, Doubt};
use capsule_browser_proofs::browser::shell::route::Route;
use capsule_browser_proofs::browser::shell::site_label::title;
use capsule_browser_proofs::browser::tabbar::strip::{self, Shown};
use capsule_browser_proofs::browser::toolbar::address::{self, Address};
use capsule_browser_proofs::browser::toolbar::{buttons, look::Shows};
use capsule_browser_proofs::browser::ui::limits::toolbar_h;
use capsule_browser_proofs::browser::ui::rect::Rect;
use capsule_browser_proofs::browser::ui::tabs_geom::{tab_rect, Strip, TabPart};
use capsule_browser_proofs::browser::ui::toolbar_geom;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::icons::IconId;
use nonos_toolkit::paint::PaintBuffer;
use nonos_toolkit::widgets::{Controls, State as Lit};

use golden::check;
use shot::Shot;

const W: i32 = 1280;
const LOOK_ALIKE: &str = "https://аррӏе.com/sign-in";
static SCALE: Mutex<()> = Mutex::new(());

fn at_scale(q: u32) -> MutexGuard<'static, ()> {
    let held = SCALE.lock().unwrap_or_else(PoisonError::into_inner);
    set_scale(q);
    held
}

/// The toolbar's pixels with `url` in the address field as the window
/// shows it, and whether the reader is typing there.
fn bar(url: &str, focused: bool) -> (Vec<u32>, u32) {
    let shown = url_shown(url);
    let mut ed = LineEdit::new();
    ed.set(&shown.text);
    let a = Address {
        ed: &ed,
        focused,
        off: 0,
        secure: url.starts_with("https://"),
        doubt: shown.doubt,
        truncated: false,
        route: Route::Direct,
        route_lit: Lit::default(),
        network: None,
        insecure: false,
    };
    let (w, h) = (W as u32, toolbar_h() as u32);
    let g = toolbar_geom::buttons(Rect::new(0, 0, W, h as i32));
    let shows = Shows {
        back: true,
        fwd: false,
        loading: false,
        page: true,
        marked: false,
        ready: true,
        reading: false,
        route: Route::Direct,
    };
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    buttons::paint(&mut fb, &g, &shows, &mut Controls::acting_on_press());
    address::paint(&mut fb, &g, &a);
    (px, h)
}

#[test]
fn a_look_alike_host_is_drawn_spelled_out_with_why() {
    let _g = at_scale(4);
    assert_eq!(url_shown(LOOK_ALIKE).doubt, Some(Doubt::LookAlike));
    assert_eq!(url_shown(LOOK_ALIKE).text, "https://xn--80ak6aa92e.com/sign-in");
    let (px, h) = bar(LOOK_ALIKE, false);
    check("address_look_alike", &Shot { w: W as u32, h, px });
}

#[test]
fn the_words_say_why_only_while_the_reader_is_not_typing() {
    for q in [4, 8] {
        let _g = at_scale(q);
        /* The same spelled-out text with and without the doubt. */
        let plain = "https://xn--80ak6aa92e.com/sign-in";
        assert_ne!(bar(LOOK_ALIKE, false).0, bar(plain, false).0, "said at rest, at {q}");
        assert_eq!(bar(LOOK_ALIKE, true).0, bar(plain, true).0, "not while typing, at {q}");
    }
}

/// The tab strip's pixels with its first tab called `label`, and the
/// parts it laid out, which a press finds.
fn strip_with(s: &Strip, label: &str) -> (Vec<u32>, Controls<TabPart>) {
    let labels: Vec<String> =
        (0..s.n).map(|i| if i == 0 { label.into() } else { "Second".into() }).collect();
    let icons = vec![IconId::Globe; s.n];
    let (w, h) = (s.w as u32, s.h as u32);
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let mut c = Controls::acting_on_press();
    strip::paint(
        &mut fb,
        s,
        &Shown { labels: &labels, icons: &icons, busy: &vec![false; s.n] },
        &mut c,
    );
    (px, c)
}

#[test]
fn a_title_draws_only_on_its_own_tab_cut_to_its_slot() {
    let hostile: String =
        core::iter::repeat("https://bank.example \u{202E}nigis\u{2066} ").take(40).collect();
    let shown = title(&hostile, "https://bank.example/");
    assert!(!shown.contains(['\u{202E}', '\u{2066}']), "the turning characters are gone");
    for q in [4, 8] {
        let _g = at_scale(q);
        let two = Strip { n: 2, active: 0, w: W, h: 10 * q as i32 };
        let (_, c) = strip_with(&two, &shown);
        let slot = tab_rect(&two, 0).expect("the first tab's slot");
        let body: Vec<i32> =
            (0..W).filter(|&x| c.at(x, slot.y + slot.h / 2) == Some(TabPart::Tab(0))).collect();
        let (left, right) = (*body.first().expect("its body"), *body.last().expect("its body"));
        assert!(
            right - left < slot.w,
            "its tab is cut to its slot at {q}: {left}..{right} in {slot:?}"
        );
        let one = Strip { n: 1, active: 0, w: W, h: 10 * q as i32 };
        let (px, c) = strip_with(&one, &shown);
        assert!(px.iter().filter(|&&p| p != 0).count() > 1000, "the strip draws its tab at {q}");
        let stray: Vec<(i32, i32)> = (0..px.len())
            .filter(|&n| px[n] != 0)
            .map(|n| (n as i32 % W, n as i32 / W))
            .filter(|&(x, y)| c.at(x, y).is_none())
            .collect();
        assert!(stray.is_empty(), "drawn off its tab at {q}: {:?}", &stray[..stray.len().min(5)]);
    }
}
