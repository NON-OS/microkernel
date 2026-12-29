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

//! The City at the largest Text size and in high contrast: in the window it
//! opens at on a 1024x768 screen, full screen there, and full screen at 1080p.
//! Every view and overlay a person brings up (Watch with its legend, Command,
//! Spectate, the street near a building and at the hall, the Work view and
//! its second page, the proofs, a receipt, the recordings, a recording
//! playing, the Agora open and with a message drafted) is painted with the
//! toolkit watching its text (toolkit text/watch.rs), and fails on any line
//! laid short with an ellipsis, cut with no mark or broken inside a word, or
//! drawn past the window's edge. In high contrast the HUD takes the
//! high-contrast roles (capsule_city hud/style.rs): solid panels, and every
//! colour it writes type in at 7:1 on them. Then the high-contrast City at the
//! largest size is held to goldens at both sizes. Its own binary: the scale,
//! the Text size and the theme are the process's. SETUP_GOLDEN=update
//! refreshes the frames.

extern crate alloc;

#[path = "../../../city_proofs/tests/hud/city/mod.rs"]
pub mod city;
#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../capsule_city/src/city/manifest.rs"]
mod manifest;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;
#[path = "../../../theme_proofs/src/wcag.rs"]
mod wcag;

use city_screen_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::{Bounds, Playhead};
use nonos_city::world::{Check, Checked};
use nonos_city::{render, City, Frame, Stats};
use nonos_eventlog::{Admission, CapsuleStart, Event, Receipt};
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::text::watch;
use nonos_toolkit::theme::{store, theme_of};
use nonos_toolkit::ttf::text_scale::{set_steps, step_count};

use city::hud::style::{
    accent, ember, glass, gold, high_contrast, ink, muted, ok_ink, on_fill, warm,
};
use city::hud::{self, AgoraView, Hud, PeerLine, Slider};
use city::mode::Mode;
use golden::check;
use shot::Shot;

/// One test at a time: the scale, the Text size and the theme are the
/// process's.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn one() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The City's content in the window it opens at on a 1024x768 screen.
fn window_on_1024() -> (u32, u32) {
    let at = fit_manifest(manifest::manifest(), 1024, 768, 0);
    let r = content_rect_at(at.width, at.height, false, quarters_for(1024, 768));
    (r.w, r.h)
}

/// A name, what is painted, and the screen whose scale it is painted at.
type Painted = (&'static str, (u32, u32), (u32, u32));

fn sizes() -> [Painted; 3] {
    [
        ("its window on 1024x768", window_on_1024(), (1024, 768)),
        ("full screen on 1024x768", (1024, 768), (1024, 768)),
        ("full screen on 1920x1080", (1920, 1080), (1920, 1080)),
    ]
}

fn peers() -> Vec<PeerLine> {
    vec![
        PeerLine { name: "harbour city".into(), records: 812, proven: Some(512), refused: false },
        PeerLine { name: String::new(), records: 40, proven: None, refused: true },
        PeerLine {
            name: "the hill above the river".into(),
            records: 9,
            proven: None,
            refused: false,
        },
    ]
}

const RECEIPT: [u8; 32] = [0x5e; 32];

/// The recorded City with two programs running, one measured, and a
/// receipt handed in, so the proofs and the receipt have rows to lay.
fn lived() -> City {
    let mut city = replay(TERMINAL16).expect("the recorded log reads");
    for (pid, m, capsule) in [(901, [0x3c; 32], "file manager"), (902, [0; 32], "terminal")] {
        let e = CapsuleStart { pid, caps: 0x8000_1819, measurement: m, capsule };
        city.apply_event(city.t_ms, &Event::CapsuleStart(e));
    }
    let receipt = Receipt { id: RECEIPT, elf_digest: [0x0e; 32], admission: Admission::LocalBuild };
    city.apply_event(city.t_ms, &Event::Receipt(receipt));
    city
}

fn passed() -> Checked {
    Checked { links: core::array::from_fn(|_| Check::Passed), extra_axioms: 74 }
}

/// Recordings as the City keeps them: named by their log's id.
fn recordings() -> Vec<String> {
    vec!["3c4f9a12e0b7d5c6.log".into(), "77aa01c4d3e2f9b8.log".into()]
}

/// A view: its name, the HUD set for it, and the Agora's state if it is up.
type View = (&'static str, fn(&mut Hud), Option<(bool, Option<&'static str>)>);

const VIEWS: [View; 18] = [
    ("Watch", |h| h.mode = Mode::Watch, None),
    ("Watch with the legend", |h| (h.mode, h.legend) = (Mode::Watch, true), None),
    ("Command", |h| h.mode = Mode::Command, None),
    ("Spectate", |h| h.mode = Mode::Spectate, None),
    ("the street near a building", |h| (h.mode, h.near) = (Mode::Street, true), None),
    ("the street at the hall", |h| (h.mode, h.at_hall) = (Mode::Street, true), None),
    ("Work", |h| h.mode = Mode::Work, None),
    ("Work, second page", |h| (h.mode, h.page) = (Mode::Work, 1), None),
    ("the proofs", |h| h.proofs = true, None),
    ("a receipt", |h| h.receipt = Some(0), None),
    (
        "a sealed receipt",
        |h| {
            h.receipt = Some(0);
            h.checks.insert(RECEIPT, passed());
        },
        None,
    ),
    (
        "a receipt with a failed link",
        |h| {
            h.receipt = Some(0);
            let mut failed = passed();
            failed.links[6] = Check::Failed("the quote's challenge is not link 6".into());
            h.checks.insert(RECEIPT, failed);
        },
        None,
    ),
    (
        "a sealed receipt, its second sheet",
        |h| {
            (h.receipt, h.sheet) = (Some(0), 1);
            h.checks.insert(RECEIPT, passed());
        },
        None,
    ),
    ("the recordings", |h| h.recordings = Some((recordings(), 0)), None),
    ("no recording kept yet", |h| h.recordings = Some((Vec::new(), 0)), None),
    (
        "a recording playing",
        |h| (h.mode, h.replaying) = (Mode::Watch, Some(recordings()[0].clone())),
        None,
    ),
    ("the Agora open", |_| {}, Some((true, None))),
    (
        "the Agora with a message drafted",
        |_| {},
        Some((false, Some("the harbour is open to visitors"))),
    ),
];

/// The City in `view`, `w` by `h`, and the text the toolkit saw cut.
fn paint(city: &City, (w, h): (u32, u32), view: &View) -> (Shot, Vec<String>) {
    let mut px = vec![0u32; (w * h) as usize];
    render(city, city.t_ms, &mut Frame::new(&mut px, w as usize, w, h).expect("a frame"));
    // The look the app starts in names itself on the keys line (app.rs).
    let mut hud = Hud { look: "ASCII", ..Hud::new() };
    (view.1)(&mut hud);
    let peers = peers();
    let address = Some("3c".repeat(96));
    let agora = view.2.map(|(open, draft)| AgoraView {
        address: address.clone(),
        status: "On the mixnet",
        open,
        peers: &peers,
        picked: 0,
        draft,
        page: 0,
    });
    let bounds = Bounds { clock: city.t_ms, first: 0, end: city.t_ms };
    let slider = Slider { playhead: Playhead::Live, bounds, label: "This machine" };
    let _ = watch::take();
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    hud::paint(&mut fb, &hud, &Stats::of(city), city, &slider, agora.as_ref(), 0);
    let cut = watch::take().into_iter().map(|(k, t)| format!("{k:?} {t:?}")).collect();
    let px = px.into_iter().map(|p| 0xFF00_0000 | p).collect();
    (Shot { w, h, px }, cut)
}

#[test]
fn no_word_of_the_city_is_cut_at_the_largest_size_or_in_high_contrast() {
    let _one = one();
    const { assert!(watch::WATCHING, "the toolkit is built watching its text") };
    let city = lived();
    let largest = step_count() - 1;
    let (mut cuts, mut frames) = (Vec::new(), 0);
    for high in [false, true] {
        store::replace(theme_of(0, high));
        assert_eq!(high_contrast(), high, "the HUD sees the theme taken");
        for (size, area, screen) in sizes() {
            learn_display(screen.0, screen.1);
            for steps in [1, largest] {
                set_steps(steps);
                for view in &VIEWS {
                    let (_, cut) = paint(&city, area, view);
                    frames += 1;
                    let at = format!(
                        "{size} ({}x{}), Text step {steps}, high contrast {high}, {}",
                        area.0, area.1, view.0
                    );
                    cuts.extend(cut.into_iter().map(|c| format!("{at}: {c}")));
                }
            }
        }
    }
    // The watch sees the City's type: squeezed far below any window it opens
    // at, some is cut, and the record says so.
    learn_display(1024, 768);
    let (_, squeezed) = paint(&city, (320, 240), &VIEWS[1]);
    assert!(!squeezed.is_empty(), "a City 320x240 at the largest size cuts nothing");
    // And a run wider than the panel it is drawn in spills, said as such.
    let mut px = vec![0u32; 400 * 100];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: 400, width: 400, height: 100 };
    let _ = watch::take();
    glass(&mut fb, 10, 10, 80, 60);
    fb.text_ttf(20, 20, "a line far wider than its panel", ink(), 16.0);
    watch::panel(None);
    let spilled = watch::take();
    let want = [(watch::Kind::Spilled, String::from("a line far wider than its panel"))];
    assert_eq!(spilled, want, "a run past its panel is seen");
    store::replace(theme_of(0, false));
    set_steps(1);
    assert!(frames >= 160, "only {frames} frames");
    assert!(cuts.is_empty(), "{} runs cut:\n{}", cuts.len(), cuts.join("\n"));
}

/// The colour a panel shows at its centre over `behind`.
fn glass_over(behind: u32) -> u32 {
    let (w, h) = (64u32, 64u32);
    let mut px = vec![behind; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    glass(&mut fb, 0, 0, w, h);
    px[(h / 2 * w + w / 2) as usize] & 0x00FF_FFFF
}

/// WCAG 1.4.6 at AAA for body text: what high contrast asks of the City,
/// past 1.4.3 at AA for body text and for large text.
const ENHANCED: f64 = 7.0;

#[test]
fn in_high_contrast_the_city_writes_at_seven_to_one_on_solid_panels() {
    const { assert!(ENHANCED > wcag::BODY && wcag::BODY > wcag::LARGE, "AAA asks more than AA") };
    let _one = one();
    store::replace(theme_of(3, true));
    let (over_white, over_black) = (glass_over(0xFFFF_FFFF), glass_over(0xFF00_0000));
    assert_eq!(over_white, over_black, "no street shows through a panel");
    let type_colours = [
        ("ink", ink()),
        ("muted", muted()),
        ("accent", accent()),
        ("ember", ember()),
        ("gold", gold()),
        ("warm", warm()),
    ];
    for (name, c) in type_colours {
        let r = wcag::ratio(c & 0x00FF_FFFF, over_white);
        assert!(r >= ENHANCED, "{name} {c:08x} on {over_white:06x}: {r:.2}:1");
    }
    for (name, fill) in
        [("accent", accent()), ("ember", ember()), ("warm", warm()), ("sealed", ok_ink())]
    {
        let r = wcag::ratio(on_fill() & 0x00FF_FFFF, fill & 0x00FF_FFFF);
        assert!(r >= ENHANCED, "dark on {name} {fill:08x}: {r:.2}:1");
    }
    store::replace(theme_of(0, false));
    assert!(!high_contrast(), "back to the usual theme");
}

#[test]
fn the_high_contrast_city_at_the_largest_size_matches_its_goldens() {
    let _one = one();
    let city = lived();
    store::replace(theme_of(0, true));
    set_steps(step_count() - 1);
    let named = [
        ("city_06_high_contrast_largest", 1),
        ("city_07_high_contrast_agora_largest", 17),
        ("city_08_high_contrast_proofs_largest", 8),
        ("city_09_high_contrast_receipt_largest", 11),
    ];
    for (size, area, screen) in [sizes()[0], sizes()[2]] {
        learn_display(screen.0, screen.1);
        for (name, at) in named {
            let (shot, cut) = paint(&city, area, &VIEWS[at]);
            assert!(cut.is_empty(), "{name} {size}: {cut:?}");
            check(name, &shot);
        }
    }
    store::replace(theme_of(0, false));
    set_steps(1);
}

/// A sealed suite awaits, its name longer than the panel is wide: at every
/// size and at the usual and the largest Text size it is drawn whole, every
/// word of it, and Y may approve it; squeezed below any window the City
/// opens at, the name is not whole and Y approves nothing.
#[test]
fn a_suite_awaiting_approval_is_named_whole_before_it_can_be_approved() {
    use city::hud::approvals::{named, takes};
    let _one = one();
    let mut city = lived();
    let suite = "rebuild the harbour ledger and run its tests on the hill machine before noon";
    city.hall.pending.insert([0x51; 32], suite.into());
    let command: View = ("Command with a suite awaiting", |h| h.mode = Mode::Command, None);
    /* Where the panels take more than a screen, the hall may stand on a later
     * page of the HUD: the suite is named there, once that page is shown. */
    let pages: [View; 3] = [
        command,
        ("Command, second page", |h| (h.mode, h.page) = (Mode::Command, 1), None),
        ("Command, third page", |h| (h.mode, h.page) = (Mode::Command, 2), None),
    ];
    let largest = step_count() - 1;
    for (size, area, screen) in sizes() {
        learn_display(screen.0, screen.1);
        for steps in [1, largest] {
            set_steps(steps);
            let at = format!("{size}, Text step {steps}");
            let mut seen = false;
            for page in &pages {
                let (_, cut) = paint(&city, area, page);
                assert!(cut.is_empty(), "{at}, {}: cut {cut:?}", page.0);
                seen |= named();
            }
            assert!(seen, "{at}: on no page is the suite named whole");
            paint(&city, area, &pages[0]);
            assert_eq!(takes(true), named(), "{at}: a yes taken unseen");
        }
    }
    learn_display(1024, 768);
    set_steps(largest);
    paint(&city, (320, 120), &command);
    assert!(!named(), "a suite squeezed out of sight counts as named");
    assert!(!takes(true) && takes(false), "Y approves, or N cannot refuse, a suite not seen");
    set_steps(1);
}
