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

//! No word of the address bar, the network notice in it or a page that
//! could not be loaded is cut, at the usual text size and the largest, in
//! the first theme and in high contrast, on a 1024-wide window and a
//! 1920-wide one. Each is painted with the toolkit watching its text
//! (toolkit text/watch.rs), and the test fails on any run laid short with
//! an ellipsis, cut with no mark, broken across lines or drawn past its
//! clip, naming it. Then the bar with Tor stopped and the no-network page
//! are held to goldens in high contrast at the largest size. Its own
//! binary: the scale, the text size, the theme and the watch are the
//! process's. SETUP_GOLDEN=update refreshes the frames.

#[path = "../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use std::sync::{Mutex, MutexGuard, PoisonError};

use capsule_browser_proofs::browser::doc_paint::paint_doc;
use capsule_browser_proofs::browser::fetch::proxy_fault::NOT_READY;
use capsule_browser_proofs::browser::fetch::render_error::render_error;
use capsule_browser_proofs::browser::fetch::words::words;
use capsule_browser_proofs::browser::layout::boxmodel::css_px;
use capsule_browser_proofs::browser::net::mixnet::standing::{
    connecting, words as standing, Standing,
};
use capsule_browser_proofs::browser::net::mixnet::{Network, Way, NO_NETWORK};
use capsule_browser_proofs::browser::omnibox::geometry::notice_w;
use capsule_browser_proofs::browser::omnibox::notice::{room, TRUNCATED};
use capsule_browser_proofs::browser::omnibox::LineEdit;
use capsule_browser_proofs::browser::shell::host_shown::url_shown;
use capsule_browser_proofs::browser::shell::route::Route;
use capsule_browser_proofs::browser::toolbar::address::{self, Address};
use capsule_browser_proofs::browser::toolbar::{buttons, look::Shows};
use capsule_browser_proofs::browser::ui::limits::toolbar_h;
use capsule_browser_proofs::browser::ui::rect::Rect;
use capsule_browser_proofs::browser::ui::toolbar_geom;
use nonos_route_link::Proxy;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::paint::PaintBuffer;
use nonos_toolkit::text::watch;
use nonos_toolkit::theme::{store, theme_of};
use nonos_toolkit::widgets::{Controls, State as Lit};

use golden::check;
use shot::Shot;

const CANVASES: [(u32, u32); 2] = [(1024, 768), (1920, 1080)];
const TOR: Way = Way::Proxy { net: Network::Tor, port: 42, proxy: Proxy::Tor };
const NYM: Way = Way::Proxy { net: Network::Nym, port: 41, proxy: Proxy::Nym };
static ONE: Mutex<()> = Mutex::new(());

fn one() -> MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn largest() -> u8 {
    text_scale::step_count() - 1
}

/// One state of the bar: the page, whether it is being typed in, how the
/// network stands, and whether the page was cut short.
struct Bar {
    name: &'static str,
    url: &'static str,
    focused: bool,
    network: Option<(&'static str, &'static str)>,
    truncated: bool,
}

/* The words of a network connecting for 59 minutes and 59 seconds, the
 * widest the count is likely to grow. */
fn an_hour(net: Network) -> Option<(&'static str, &'static str)> {
    let (long, short) = connecting(net, Some(3599)).unwrap();
    Some((long.leak(), short.leak()))
}

fn bars() -> Vec<Bar> {
    let b = |name, url, focused, network, truncated| Bar { name, url, focused, network, truncated };
    let (tor, nym) = (Network::Tor, Network::Nym);
    vec![
        b("a page", "https://example.org/news", false, None, false),
        b("plain http", "http://example.org/", false, None, false),
        b("a look-alike host", "https://аррӏе.com/sign-in", false, None, false),
        b("a page cut short", "https://example.org/big", false, None, true),
        b("typing", "https://example.org/news", true, None, false),
        b(
            "Tor stopped",
            "https://example.org/news",
            false,
            standing(tor, Some(Standing::Stopped)),
            false,
        ),
        b(
            "Tor connecting",
            "https://example.org/news",
            false,
            standing(tor, Some(Standing::Connecting)),
            false,
        ),
        b("Tor connecting an hour", "https://example.org/news", false, an_hour(tor), false),
        b(
            "Nym stopped",
            "https://example.org/news",
            false,
            standing(nym, Some(Standing::Stopped)),
            false,
        ),
    ]
}

/// The toolbar `w` wide in state `bar`, and what the watch saw cut.
fn bar(w: u32, bar: &Bar) -> (Shot, Vec<String>) {
    let shown = url_shown(bar.url);
    let mut ed = LineEdit::new();
    ed.set(&shown.text);
    let a = Address {
        ed: &ed,
        focused: bar.focused,
        off: 0,
        secure: bar.url.starts_with("https://"),
        doubt: shown.doubt,
        truncated: bar.truncated,
        route: Route::Tor,
        route_lit: Lit::default(),
        network: bar.network,
        insecure: bar.url.starts_with("http://"),
    };
    let h = toolbar_h() as u32;
    let g = toolbar_geom::buttons(Rect::new(0, 0, w as i32, h as i32));
    let shows = Shows {
        back: true,
        fwd: false,
        loading: false,
        page: true,
        marked: false,
        ready: true,
        reading: false,
        route: Route::Tor,
    };
    let mut px = vec![0u32; (w * h) as usize];
    let _ = watch::take();
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    buttons::paint(&mut fb, &g, &shows, &mut Controls::acting_on_press());
    address::paint(&mut fb, &g, &a);
    (Shot { w, h, px }, seen())
}

fn seen() -> Vec<String> {
    watch::take().into_iter().map(|(k, t)| format!("{k:?} {t:?}")).collect()
}

/// What each page that could not be loaded says, by name.
fn pages() -> Vec<(&'static str, String)> {
    let host = "shop.example";
    vec![
        ("no address", words("dns failed", Way::Direct, host)),
        ("no DNS", words("dns unreachable", Way::Direct, host)),
        ("DNS refused", words("dns refused", Way::Direct, host)),
        ("no connection", words("connect failed", Way::Direct, host)),
        ("timed out", words("timed out", TOR, host)),
        ("no direct network", words(Network::Direct.absent(), Way::Direct, host)),
        ("Tor not up", words(NOT_READY, TOR, host)),
        ("Nym not up", words(NOT_READY, NYM, host)),
        ("Tor not running", words(Network::Tor.absent(), TOR, host)),
        ("Tor refused", words("socks connect rejected", TOR, host)),
        ("no network", words(NO_NETWORK, TOR, host)),
    ]
}

/// The page saying `said` on a `w`x`h` tab, and what the watch saw cut.
fn page(w: u32, h: u32, said: &str) -> (Shot, Vec<String>) {
    let doc = render_error(said, css_px(w as i32) as u32);
    let mut px = vec![0u32; (w * h) as usize];
    let _ = watch::take();
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    paint_doc(Some(&doc), "", 0, &mut fb);
    (Shot { w, h, px }, seen())
}

/// The watch itself, on the paths the browser draws by: a page narrower
/// than its own margins is seen clipped, and every run of the bar, held to
/// a panel of one pixel, is seen past it. A word too long for a page that
/// has room is broken over lines, so nothing of it is cut. The bar scrolls its address in the field
/// and picks the network words that fit, so its runs are whole by
/// construction; this shows they are watched all the same.
fn watch_sees_a_cut() {
    let (_, cut) = page(80, 400, "Antidisestablishmentarianism is long.");
    assert!(cut.is_empty(), "a long word is broken over lines: {cut:?}");
    let (_, cut) = page(8, 400, "Antidisestablishmentarianism");
    assert!(cut.iter().any(|c| c.starts_with("Clipped")), "{cut:?}");
    let stopped = bars().into_iter().find(|b| b.name == "Tor stopped").unwrap();
    watch::panel(Some([0, 0, 1, 1]));
    let (_, cut) = bar(1024, &stopped);
    watch::panel(None);
    let (long, _) = stopped.network.unwrap();
    for run in ["example.org", "/news", long, "Tor"] {
        assert!(cut.iter().any(|c| c.starts_with("Spilled") && c.contains(run)), "{run}: {cut:?}");
    }
}

/* One test: the scale, the text size and the theme are one setting each. */
#[test]
fn no_word_of_the_bar_or_an_error_page_is_cut() {
    let _one = one();
    const { assert!(watch::WATCHING, "the toolkit is built watching its text") };
    set_scale(4);
    let mut cuts = Vec::new();
    let mut frames = 0;
    for high in [false, true] {
        store::replace(theme_of(0, high));
        for steps in [1, largest()] {
            text_scale::set_steps(steps);
            if steps == 1 && !high {
                watch_sees_a_cut();
            }
            for (w, h) in CANVASES {
                let at = format!("{w}x{h} text step {steps} high contrast {high}");
                for b in bars() {
                    let (_, cut) = bar(w, &b);
                    frames += 1;
                    cuts.extend(cut.into_iter().map(|c| format!("{at}, bar {}: {c}", b.name)));
                }
                for (name, said) in pages() {
                    let (_, cut) = page(w, h, &said);
                    frames += 1;
                    cuts.extend(cut.into_iter().map(|c| format!("{at}, page {name}: {c}")));
                }
            }
        }
    }
    store::replace(theme_of(0, false));
    text_scale::set_steps(1);
    assert!(frames >= 150, "only {frames} frames");
    assert!(cuts.is_empty(), "{} runs cut:\n{}", cuts.len(), cuts.join("\n"));
}

#[test]
fn the_high_contrast_bar_and_page_at_the_largest_size_match_their_goldens() {
    let _one = one();
    set_scale(4);
    store::replace(theme_of(0, true));
    text_scale::set_steps(largest());
    let stopped = bars().into_iter().find(|b| b.name == "Tor stopped").unwrap();
    let (shot, cut) = bar(1024, &stopped);
    assert!(cut.is_empty(), "{cut:?}");
    check("high_contrast_tor_stopped_largest", &shot);
    let (shot, cut) = page(1024, 768, &words(NO_NETWORK, TOR, "shop.example"));
    assert!(cut.is_empty(), "{cut:?}");
    check("high_contrast_no_network_largest", &shot);
    store::replace(theme_of(0, false));
    text_scale::set_steps(1);
}

#[test]
fn the_cut_page_takes_the_room_its_words_need_at_every_text_size() {
    let _one = one();
    set_scale(4);
    let mut last = 0;
    for steps in 0..text_scale::step_count() {
        text_scale::set_steps(steps);
        let w = notice_w();
        assert_eq!(w, room(TRUNCATED), "step {steps}");
        assert!(w >= last, "step {steps}: {w} after {last}");
        last = w;
    }
    text_scale::set_steps(1);
    assert!(last > notice_w(), "the largest needs more room than the usual");
}
