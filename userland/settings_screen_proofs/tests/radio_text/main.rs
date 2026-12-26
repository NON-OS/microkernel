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

//! No word of the Wi-Fi or Bluetooth pages is cut at the usual or the
//! largest Text size, in the usual theme and in high contrast, in the window
//! the runner opens on a 1024x768 screen and on 1080p. Every state a person
//! brings these pages to (a scan with long names, a join that failed, a
//! network lost, each step of a join and its time-outs, Wi-Fi off, Bluetooth
//! scanning, off, pairing, a failed
//! pairing, the battery saving) is painted whole, at the window's width, with
//! the toolkit watching its text (toolkit text/watch.rs), and fails on any
//! line laid short with an ellipsis, any run cut or drawn past its clip, and
//! any word broken across lines, naming it. Then the high contrast pages, as
//! the 1024x768 window shows them, are held to goldens, at the usual Text
//! size and at the largest, where the rows grow to hold their words. Its
//! own binary: the Text size and the theme are the process's.
//! SETUP_GOLDEN=update refreshes the frames.

#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::PaintBuffer;
use nonos_bt_proto::ops::{IDLE, SCANNING, SECURING};
use nonos_bt_proto::{Asked, Failed, Health, Link, VERSION};
use nonos_policy_proto::Field;
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::text::watch;
use nonos_toolkit::theme::{store, theme_of};
use nonos_wifi_client::{ConnectResult, LinkEnded, ScanNetwork};
use settings_screen_proofs::bluetooth::panel::Reach;
use settings_screen_proofs::settings::manifest::manifest;
use settings_screen_proofs::settings::paint::paint;
use settings_screen_proofs::settings::schema::blocks_for;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::power::Battery;
use settings_screen_proofs::settings::state::wifi::kinds::WifiConnect;
use settings_screen_proofs::settings::state::wifi::pending::{Pending, Work};
use settings_screen_proofs::settings::state::{state_new, store_value, view_h, FieldValue, State};
use settings_screen_proofs::settings::ui::scroll::max_scroll;
use settings_screen_proofs::settings::ui::walk::{walk, Item};

use golden::check;
use shot::Shot;

const CANVASES: [(u32, u32); 2] = [(1024, 768), (1920, 1080)];

/// One test at a time: the Text size and the theme are the process's.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn one() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// A page in the window the runner opens on a `canvas` screen at Text step
/// `step`.
fn page(canvas: (u32, u32), step: u8, section: Section) -> State {
    let (dw, dh) = canvas;
    text_scale::set_steps(step);
    learn_display(dw, dh);
    let mut m = manifest();
    (m.width, m.height) = (scale().px(m.width), scale().px(m.height));
    let at = fit_manifest(m, dw, dh, 0);
    let c = content_rect_at(at.width, at.height, false, quarters_for(dw, dh));
    let mut s = state_new();
    (s.win_w, s.win_h) = (c.w, c.h);
    s.section = section;
    s.battery = Battery::Percent(64);
    s
}

/// Names as long as a scan brings: two words that run long, one at the
/// longest a name can be, a short one and a hidden one.
const NETWORKS: [(&[u8], u8, bool); 5] = [
    (b"Home", 90, true),
    (b"Riverside Library Public Wi-Fi", 45, true),
    (b"Grand Central Terminal Free WiFi", 30, true),
    (b"Station Cafe", 10, false),
    (b"", 70, true),
];

fn scanned(s: &mut State) {
    for (i, &(ssid, signal, secured)) in NETWORKS.iter().enumerate() {
        s.wifi_networks[i] = ScanNetwork::new(ssid, signal, secured);
    }
    s.wifi_network_count = NETWORKS.len();
    s.wifi.saved[0] = s.wifi_networks[0];
    s.wifi.saved_count = 1;
}

type Setup = Box<dyn Fn(&mut State)>;

fn wifi_states() -> Vec<(&'static str, Setup)> {
    vec![
        ("Wi-Fi, a scan", Box::new(scanned)),
        (
            "Wi-Fi, a wrong passphrase",
            Box::new(|s: &mut State| {
                scanned(s);
                let wrong = ConnectResult { code: -6, sent: 4, eapol: 2, ..Default::default() };
                s.wifi_connect = WifiConnect::Failed(wrong);
            }),
        ),
        (
            "Wi-Fi, a network not heard",
            Box::new(|s: &mut State| {
                scanned(s);
                s.wifi.join_net = s.wifi_networks[3];
                s.wifi_connect =
                    WifiConnect::Failed(ConnectResult { code: -2, ..Default::default() });
            }),
        ),
        (
            "Wi-Fi, a network lost",
            Box::new(|s: &mut State| {
                scanned(s);
                s.wifi_connect = WifiConnect::Connected;
                let mut link = nonos_wifi_client::Link::default();
                (link.associated, link.ended) = (false, LinkEnded::Lost);
                s.wifi.link = Some(link);
            }),
        ),
        ("Wi-Fi, nothing heard", Box::new(|s: &mut State| s.wifi_network_count = 0)),
        (
            "Wi-Fi, off",
            Box::new(|s: &mut State| {
                store_value(s, Field::WifiRadio, FieldValue::Bool(false));
            }),
        ),
        (
            "Wi-Fi, connecting",
            Box::new(|s: &mut State| {
                s.wifi.pending = Pending::Out(Work::Join);
                s.wifi.join_out_ms = Some(nonos_libc::mk_uptime_ms());
            }),
        ),
        (
            "Wi-Fi, no answer from the driver",
            Box::new(|s: &mut State| {
                s.wifi.pending = Pending::Out(Work::Join);
                s.wifi.join_out_ms = Some(nonos_libc::mk_uptime_ms() - 40_000);
            }),
        ),
        (
            "Wi-Fi, getting an address",
            Box::new(|s: &mut State| {
                s.wifi_connect = WifiConnect::Connected;
                s.wifi.joined_ms = Some(nonos_libc::mk_uptime_ms());
            }),
        ),
        (
            "Wi-Fi, no address",
            Box::new(|s: &mut State| {
                s.wifi_connect = WifiConnect::Connected;
                s.wifi.joined_ms = Some(nonos_libc::mk_uptime_ms() - 40_000);
            }),
        ),
        (
            "Wi-Fi, the battery saving",
            Box::new(|s: &mut State| {
                scanned(s);
                s.battery = Battery::Percent(12);
            }),
        ),
    ]
}

fn bt_up(s: &mut State, state: u8, flags: u8) {
    s.bt.reach = Reach::Answered;
    s.bt.health = Some(Health { version: VERSION, controller: true });
    s.bt.link = Some(Link { state, flags, place: 0 });
    store_value(s, Field::BluetoothRadio, FieldValue::Bool(true));
}

fn bt_states() -> Vec<(&'static str, Setup)> {
    vec![
        ("Bluetooth, looking", Box::new(|s: &mut State| bt_up(s, SCANNING, Link::SCANNING))),
        ("Bluetooth, scanning off", Box::new(|s: &mut State| bt_up(s, IDLE, 0))),
        (
            "Bluetooth, the switch off",
            Box::new(|s: &mut State| {
                bt_up(s, IDLE, 0);
                store_value(s, Field::BluetoothRadio, FieldValue::Bool(false));
            }),
        ),
        (
            "Bluetooth, digits to type",
            Box::new(|s: &mut State| {
                bt_up(s, SECURING, Link::WAITING | Link::WINDOW | Link::SCANNING);
                assert!(s.bt.took_asked(&Asked::Enter.write()));
            }),
        ),
        (
            "Bluetooth, a number to check",
            Box::new(|s: &mut State| {
                bt_up(s, SECURING, Link::WAITING | Link::WINDOW | Link::SCANNING);
                assert!(s.bt.took_asked(&Asked::Confirm(271_828).write()));
            }),
        ),
        (
            "Bluetooth, a device lost mid-pairing",
            Box::new(|s: &mut State| {
                bt_up(s, SCANNING, Link::WINDOW | Link::SCANNING);
                let gone = Failed { reason: 0x08, by_peer: false, lost: true };
                assert!(s.bt.took_failed(&Failed::write(Some(gone))));
            }),
        ),
        (
            "Bluetooth, the battery saving",
            Box::new(|s: &mut State| {
                bt_up(s, SCANNING, Link::SCANNING);
                s.battery = Battery::Percent(12);
            }),
        ),
    ]
}

fn shot(s: &State) -> Shot {
    let (w, h) = (s.win_w, s.win_h);
    let mut px = vec![0u32; (w * h) as usize];
    paint(s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    Shot { w, h, px }
}

/// The text the toolkit saw cut on the whole page at once: the window keeps
/// its width, the one a word must fit across, and is grown down until the
/// page needs no scrolling, so a run the pane's foot or top slices while
/// scrolling is not taken for a cut word.
fn cuts_on_the_whole_page(s: &mut State) -> Vec<String> {
    for _ in 0..8 {
        let more = max_scroll(s, view_h(s));
        if more == 0 {
            break;
        }
        s.win_h += more;
    }
    assert_eq!(max_scroll(s, view_h(s)), 0, "the whole page shows");
    let _ = watch::take();
    let _ = shot(s);
    watch::take().into_iter().map(|(k, t)| format!("{k:?} {t:?}")).collect()
}

fn every() -> Vec<(Section, &'static str, Setup)> {
    let mut all = Vec::new();
    all.extend(wifi_states().into_iter().map(|(n, f)| (Section::Wifi, n, f)));
    all.extend(bt_states().into_iter().map(|(n, f)| (Section::Bluetooth, n, f)));
    all
}

#[test]
fn no_radio_word_is_cut_on_1024x768_or_in_high_contrast() {
    let _one = one();
    const { assert!(watch::WATCHING, "the toolkit is built watching its text") };
    let mut cuts = Vec::new();
    let mut frames = 0;
    for high in [false, true] {
        store::replace(theme_of(0, high));
        for canvas in CANVASES {
            for step in [1, text_scale::step_count() - 1] {
                for (section, name, setup) in every() {
                    let mut s = page(canvas, step, section);
                    setup(&mut s);
                    let cut = cuts_on_the_whole_page(&mut s);
                    frames += 1;
                    let at = format!(
                        "{}x{} Text step {step} high contrast {high}, {name}",
                        canvas.0, canvas.1
                    );
                    cuts.extend(cut.into_iter().map(|c| format!("{at}: {c}")));
                }
            }
        }
    }
    store::replace(theme_of(0, false));
    text_scale::set_steps(1);
    assert_eq!(frames, 144, "every state, canvas, size and theme");
    assert!(cuts.is_empty(), "{} runs cut:\n{}", cuts.len(), cuts.join("\n"));
}

#[test]
fn the_high_contrast_radio_pages_match_their_goldens() {
    let _one = one();
    let big = text_scale::step_count() - 1;
    // At the largest size, each scrolled to the card its state is about.
    let named: [(&str, Section, usize, u8, &str); 8] = [
        ("settings_radio_01_wifi_scan_high_contrast", Section::Wifi, 0, 1, ""),
        ("settings_radio_02_wifi_failed_high_contrast", Section::Wifi, 1, 1, ""),
        ("settings_radio_03_bt_looking_high_contrast", Section::Bluetooth, 0, 1, ""),
        ("settings_radio_04_bt_digits_high_contrast", Section::Bluetooth, 3, 1, ""),
        ("settings_radio_05_wifi_scan_largest_high_contrast", Section::Wifi, 0, big, "Networks"),
        (
            "settings_radio_06_wifi_failed_largest_high_contrast",
            Section::Wifi,
            1,
            big,
            "Connection",
        ),
        (
            "settings_radio_07_bt_looking_largest_high_contrast",
            Section::Bluetooth,
            0,
            big,
            "Bluetooth",
        ),
        (
            "settings_radio_08_bt_digits_largest_high_contrast",
            Section::Bluetooth,
            3,
            big,
            "Pair a device",
        ),
    ];
    store::replace(theme_of(0, true));
    for (name, section, which, step, card) in named {
        let states = if section == Section::Wifi { wifi_states() } else { bt_states() };
        let mut s = page(CANVASES[0], step, section);
        (states[which].1)(&mut s);
        scroll_to(&mut s, card);
        check(name, &shot(&s));
    }
    store::replace(theme_of(0, false));
    text_scale::set_steps(1);
}

/// The pane scrolled so the card titled `title` heads it, as far as the
/// page scrolls; none named, the page stays at its top.
fn scroll_to(s: &mut State, title: &str) {
    let blocks = blocks_for(s.section);
    let mut top = None;
    walk(s, |y, _, item| {
        if let Item::Card(bi) = item {
            if blocks[bi].title == title && top.is_none() {
                top = Some(y);
            }
        }
    });
    let Some(y) = top else { return };
    let i = s.section.index();
    s.scroll_px[i] = y.min(max_scroll(s, view_h(s)));
}
