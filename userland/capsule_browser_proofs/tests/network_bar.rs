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

//! The address bar says how Tor or the mixnet stands when it is not up:
//! connecting, or stopped with what to do, from what the browser already
//! heard of it (net/mixnet/standing.rs), and nothing once it is up. The
//! address's own words come first, and none is said while the reader
//! types. Its own binary, so the scale races no other test.
//! SETUP_GOLDEN=update refreshes the frame.

#[path = "../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use std::sync::{Mutex, MutexGuard, PoisonError};

use capsule_browser_proofs::browser::net::mixnet::standing::{
    connecting, last, note, said, seconds, standing, waited, words, Standing,
};
use capsule_browser_proofs::browser::net::mixnet::status::{Heard, Progress};
use capsule_browser_proofs::browser::net::mixnet::Network;
use capsule_browser_proofs::browser::omnibox::LineEdit;
use capsule_browser_proofs::browser::shell::host_shown::{url_shown, Doubt};
use capsule_browser_proofs::browser::shell::route::Route;
use capsule_browser_proofs::browser::toolbar::address::{self, Address};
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
const PAGE: &str = "https://example.org/news";
static SCALE: Mutex<()> = Mutex::new(());
/* How each network stands is the process's: one test of it at a time. */
static STANDING: Mutex<()> = Mutex::new(());

fn one_standing() -> MutexGuard<'static, ()> {
    STANDING.lock().unwrap_or_else(PoisonError::into_inner)
}

fn at_scale(q: u32) -> MutexGuard<'static, ()> {
    let held = SCALE.lock().unwrap_or_else(PoisonError::into_inner);
    set_scale(q);
    held
}

/// The toolbar's pixels on Tor with `url`, saying `network`.
fn bar(url: &str, focused: bool, network: Option<(&str, &str)>) -> (Vec<u32>, u32) {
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
        route: Route::Tor,
        route_lit: Lit::default(),
        network,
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
        route: Route::Tor,
    };
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    buttons::paint(&mut fb, &g, &shows, &mut Controls::acting_on_press());
    address::paint(&mut fb, &g, &a);
    (px, h)
}

fn progress(ready: bool, unavailable: Option<u8>) -> Heard {
    Heard::Known(Progress { ready, step: 2, steps: 5, silent: None, unavailable })
}

#[test]
fn what_the_proxy_said_is_how_its_network_stands() {
    let _one = one_standing();
    assert_eq!(standing(progress(true, None)), Some(Standing::Up));
    assert_eq!(standing(progress(false, None)), Some(Standing::Connecting));
    assert_eq!(standing(progress(false, Some(1))), Some(Standing::Stopped));
    assert_eq!(standing(Heard::Busy), Some(Standing::Connecting), "in a long call of its own");
    assert_eq!(standing(Heard::Unknown), None, "a proxy too old to say");
    /* Kept per network, and a change said once. */
    assert!(note(Network::Tor, Standing::Connecting));
    assert!(!note(Network::Tor, Standing::Connecting));
    assert!(note(Network::Nym, Standing::Stopped));
    assert_eq!(
        (last(Network::Tor), last(Network::Nym)),
        (Some(Standing::Connecting), Some(Standing::Stopped))
    );
    assert!(!note(Network::Direct, Standing::Stopped) && last(Network::Direct).is_none());
}

#[test]
fn the_bar_says_what_to_do_and_nothing_once_up() {
    assert_eq!(words(Network::Tor, Some(Standing::Up)), None);
    assert_eq!(words(Network::Tor, None), None, "nothing heard, nothing said");
    assert_eq!(words(Network::Direct, Some(Standing::Stopped)), None);
    for net in [Network::Tor, Network::Nym] {
        let (long, short) = words(net, Some(Standing::Stopped)).unwrap();
        let badge = if net == Network::Tor { "Tor" } else { "Mixnet" };
        assert!(long.contains(&format!("press {badge} to choose another network")), "{long}");
        assert!(short.ends_with("stopped") && long.len() > short.len());
        let (long, short) = words(net, Some(Standing::Connecting)).unwrap();
        assert!(long.starts_with("Connecting through ") && long.ends_with('\u{2026}'), "{long}");
        assert!(short.ends_with('\u{2026}') && long.len() > short.len());
        for w in [long, short] {
            assert!(!w.contains("net.") && !w.contains("socks"), "no service names: {w}");
        }
    }
}

#[test]
fn a_stopped_network_is_said_on_the_bar() {
    let _g = at_scale(4);
    let stopped = words(Network::Tor, Some(Standing::Stopped));
    let (px, h) = bar(PAGE, false, stopped);
    check("address_tor_stopped", &Shot { w: W as u32, h, px: px.clone() });
    let counted = connecting(Network::Tor, Some(42)).unwrap();
    let counted = Some((counted.0.as_str(), counted.1.as_str()));
    check("address_tor_connecting", &Shot { w: W as u32, h, px: bar(PAGE, false, counted).0 });
    let connecting = words(Network::Tor, Some(Standing::Connecting));
    let none = bar(PAGE, false, None).0;
    assert_ne!(bar(PAGE, false, connecting).0, none, "connecting is said");
    assert_ne!(bar(PAGE, false, connecting).0, px, "and differs from stopped");
    assert_eq!(bar(PAGE, true, stopped).0, bar(PAGE, true, None).0, "not while typing");
    /* The address's own words come first: a look-alike host says why. */
    let look_alike = "https://аррӏе.com/sign-in";
    assert_eq!(url_shown(look_alike).doubt, Some(Doubt::LookAlike));
    assert_eq!(bar(look_alike, false, stopped).0, bar(look_alike, false, None).0);
}

/* What feeds the bar: each status answer heard while a page waits, a
 * proxy that would not open a stream, and a page that came over it. */
#[test]
fn the_bar_hears_only_what_a_load_already_asked() {
    let step = include_str!("../../capsule_browser/src/browser/fetch/nav/step.rs");
    assert!(step
        .contains("Way::Proxy { net, port, .. } if waiting(f, now) => Some((net, heard(port))),"));
    assert!(step.contains(".is_some_and(|(net, s)| note(net, s));"));
    assert!(step.contains("if let (Way::Proxy { net, .. }, None) = (job.way, job.error) {\n        note(net, Standing::Up);"));
    let open = include_str!("../../capsule_browser/src/browser/fetch/open.rs");
    assert!(open.contains("note(net, Standing::Stopped);\n            net.absent()"));
    let standing = include_str!("../../capsule_browser/src/browser/net/mixnet/standing.rs");
    assert!(!standing.contains("exchange(") && !standing.contains("ipc_call"), "it asks nothing");
    assert!(step.contains("let turned = said.is_some_and(|(net, _)| waited(net, now));"));
    assert!(step.contains("if changed || turned {"), "drawn again as the seconds turn");
    let pill = include_str!("../../capsule_browser/src/browser/paint/toolbar/pill.rs");
    assert!(pill.contains("standing::said(crate::browser::net::mixnet::chosen())"));
    assert!(pill.contains("        network: said.as_ref().map(|(long, short)| (long.as_str(), short.as_str())),\n"), "the field is given it");
}

/* While Tor connects the bar says for how long, from when the browser
 * first heard it connecting to when it last heard so: the count stops
 * when nothing asks, and goes once it is up or stopped. */
#[test]
fn the_bar_counts_the_seconds_tor_has_been_connecting() {
    let _one = one_standing();
    let tor = Network::Tor;
    assert_eq!(
        connecting(tor, Some(23)).unwrap(),
        ("Connecting through Tor\u{2026} 23 s".into(), "Tor\u{2026} 23 s".into())
    );
    assert_eq!(connecting(tor, None).unwrap().0, "Connecting through Tor\u{2026}");
    assert_eq!(connecting(Network::Direct, Some(1)), None);
    note(tor, Standing::Up);
    assert!(!waited(tor, 5_000) && seconds(tor).is_none(), "up: nothing counted");
    note(tor, Standing::Connecting);
    assert!(waited(tor, 10_000), "first heard: drawn");
    assert_eq!(seconds(tor), Some(0));
    assert!(!waited(tor, 10_600), "the same second");
    assert!(waited(tor, 11_000), "a second turned");
    assert!(waited(tor, 33_400));
    assert_eq!(seconds(tor), Some(23));
    assert_eq!(said(tor).unwrap().0, "Connecting through Tor\u{2026} 23 s");
    assert!(!note(tor, Standing::Connecting), "still connecting");
    assert_eq!(seconds(tor), Some(23), "the count stands until heard again");
    note(tor, Standing::Stopped);
    assert_eq!((seconds(tor), said(tor).unwrap().1.as_str()), (None, "Tor stopped"));
    note(tor, Standing::Connecting);
    waited(tor, 90_000);
    assert_eq!(seconds(tor), Some(0), "a new connection counts from its start");
    note(tor, Standing::Up);
    assert_eq!(said(tor), None);
}
