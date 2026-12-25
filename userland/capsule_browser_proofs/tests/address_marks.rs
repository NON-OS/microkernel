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

//! The address at rest: the whole host shown, the domain the page belongs
//! to set apart from the rest in the text's own ink, and an http page
//! saying "Not secure" before it; while the reader types, the text is
//! theirs alone. A paste comes in as one line with nothing hidden in it.
//! Its own binary, so the scale races no other test. SETUP_GOLDEN=update
//! refreshes the frame.

#[path = "../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use std::sync::{Mutex, MutexGuard, PoisonError};

use capsule_browser_proofs::browser::omnibox::paste::pasted;
use capsule_browser_proofs::browser::omnibox::LineEdit;
use capsule_browser_proofs::browser::shell::host_shown::{domain_span, url_shown};
use capsule_browser_proofs::browser::shell::route::Route;
use capsule_browser_proofs::browser::toolbar::address::{self, Address, NOT_SECURE};
use capsule_browser_proofs::browser::toolbar::{buttons, look::Shows};
use capsule_browser_proofs::browser::ui::limits::toolbar_h;
use capsule_browser_proofs::browser::ui::rect::Rect;
use capsule_browser_proofs::browser::ui::toolbar_geom;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::paint::PaintBuffer;
use nonos_toolkit::widgets::{Controls, State as Lit};

use golden::check;
use shot::Shot;

const W: i32 = 1280;
const PLAIN: &str = "http://news.shop.example.co.uk/today?item=7";
static SCALE: Mutex<()> = Mutex::new(());

fn at_scale(q: u32) -> MutexGuard<'static, ()> {
    let held = SCALE.lock().unwrap_or_else(PoisonError::into_inner);
    set_scale(q);
    held
}

/// The toolbar's pixels with `url` in the address field.
fn bar(url: &str, focused: bool) -> Vec<u32> {
    marked(url, focused, url.starts_with("http://"))
}

/// The same, saying or not that the page is not secure.
fn marked(url: &str, focused: bool, insecure: bool) -> Vec<u32> {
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
        insecure,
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
    px
}

#[test]
fn the_domain_the_page_belongs_to_is_set_apart() {
    fn span(url: &str) -> Option<&str> {
        domain_span(url).map(|(a, b)| &url[a..b])
    }
    assert_eq!(span(PLAIN), Some("example.co.uk"));
    assert_eq!(span("https://www.example.org/a"), Some("example.org"));
    assert_eq!(span("https://Mail.Example.COM:8443/x"), Some("Example.COM"));
    assert_eq!(span("http://10.0.2.2:8080/"), Some("10.0.2.2"), "an address is its own");
    assert_eq!(span("https://example.org"), Some("example.org"));
    assert_eq!(span("about:blank"), None);
    assert_eq!(span("search words"), None);
    /* The host in its ASCII form when it is doubted, set apart the same. */
    let shown = url_shown("https://аррӏе.com/sign-in").text;
    assert_eq!(span(&shown), Some("xn--80ak6aa92e.com"));
}

#[test]
fn an_http_page_says_not_secure_at_rest_and_its_domain_stands_out() {
    let _g = at_scale(4);
    let px = bar(PLAIN, false);
    let h = toolbar_h() as u32;
    check("address_not_secure", &Shot { w: W as u32, h, px: px.clone() });
    assert_eq!(NOT_SECURE, "Not secure");
    let https = PLAIN.replacen("http://", "https://", 1);
    assert_ne!(bar(&https, false), px, "https says nothing of it");
    /* While typing, neither the words nor the marks: the text is plain,
     * as the same text of an https page is. */
    assert_eq!(bar(PLAIN, true), marked(PLAIN, true, false));
    assert_ne!(bar(PLAIN, true), px);
    /* At rest the words take their room before the address. */
    assert_ne!(px, marked(PLAIN, false, false));
}

#[test]
fn a_paste_comes_in_as_one_line_with_nothing_hidden() {
    let cases = [
        ("https://a.example/\r\n", "https://a.example/"),
        ("one\ntwo", "onetwo"),
        ("a\tb", "a b"),
        ("bank.example\u{202E}gnp.exe", "bank.examplegnp.exe"),
        ("\u{2066}x\u{2069}\u{200B}y\u{FEFF}", "xy"),
        ("ctl\u{0007}\u{001B}[31m", "ctl[31m"),
        ("\u{061C}left\u{200F}", "left"),
        ("plain words, kept", "plain words, kept"),
    ];
    for (raw, want) in cases {
        assert_eq!(pasted(raw.as_bytes()), want, "{raw:?}");
    }
    assert_eq!(pasted(b"\xff\xfeok"), "\u{FFFD}\u{FFFD}ok", "bytes that are no text are said so");
    let keys = include_str!("../../capsule_browser/src/browser/event/line_keys.rs");
    assert!(keys.contains("ed.replace_selection(&pasted(&buf[..n]));"), "every paste");
}

/* Where the window draws it: the marks and the words at rest only, and
 * the words for a page shown over http. */
#[test]
fn the_window_marks_only_an_address_at_rest() {
    let paint = include_str!("../../capsule_browser/src/browser/paint/toolbar/address.rs");
    assert!(paint.contains("match domain_span(&a.ed.text).filter(|_| !a.focused) {"));
    assert!(paint.contains("let lead_room = match a.insecure && !a.focused {"));
    let pill = include_str!("../../capsule_browser/src/browser/paint/toolbar/pill.rs");
    let insecure = "insecure: !home && state.view == View::Page && state.ui.current_url.starts_with(\"http://\"),";
    assert!(pill
        .replace("\n", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .contains(&insecure.split_whitespace().collect::<Vec<_>>().join(" ")));
}
