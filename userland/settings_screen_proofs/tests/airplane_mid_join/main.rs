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

//! Airplane mode turned on fifty times in the middle of a Wi-Fi join and a
//! Bluetooth pairing, from the Settings page. Each round a join of a
//! secured network is asked with its passphrase typed, and the Bluetooth
//! device has asked for its digits and three are typed; then Airplane mode
//! goes on, through what the page does once the store has taken it
//! (`took_bool`), and the page is ticked and painted. Both radios read off,
//! the join is not run and nothing is left asked, the passphrase, the
//! pairing's question and its digits are gone. A join already out with the
//! worker when the mode went on, that comes back joined, is left at once and
//! never said joined (state/wifi/landed.rs): each round holds that with the
//! page's radio as it reads then. Over the fifty rounds the heap the page
//! holds does not grow. Its own binary, for its allocator: every
//! allocation of the process is counted. The Bluetooth driver ends a live
//! link itself within a second of its switch reading off (bt_usb
//! run/power.rs).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};

struct Counted;
static LIVE: AtomicIsize = AtomicIsize::new(0);
// SAFETY: every call is handed straight to System, which upholds
// GlobalAlloc's contract; the count beside it touches no memory.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        LIVE.fetch_add(l.size() as isize, Relaxed);
        // SAFETY: the caller's layout, passed on as GlobalAlloc::alloc got it.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size() as isize, Relaxed);
        // SAFETY: p came from System.alloc above with this same layout.
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counted = Counted;

use nonos_app_skeleton::PaintBuffer;
use nonos_bt_proto::ops::SECURING;
use nonos_bt_proto::{Asked, Health, Link, VERSION};
use nonos_policy_proto::Field;
use nonos_wifi_client::ScanNetwork;
use settings_screen_proofs::bluetooth::panel::Reach;
use settings_screen_proofs::settings::event::commit_bool::took_bool;
use settings_screen_proofs::settings::paint::paint;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::wifi::landed::{landed, Landed};
use settings_screen_proofs::settings::state::wifi::pending::{Pending, Work};
use settings_screen_proofs::settings::state::wifi::step::step_wifi;
use settings_screen_proofs::settings::state::{
    cached_value, state_new, store_value, FieldValue, State, WifiConnect,
};

const ROUNDS: usize = 50;

fn page() -> State {
    let mut s = state_new();
    (s.win_w, s.win_h) = (928, 593);
    s
}

/// Both radios on, as the store reads them back once Airplane mode is off;
/// the host has no store to read them from.
fn radios_on(s: &mut State) {
    store_value(s, Field::WifiRadio, FieldValue::Bool(true));
    store_value(s, Field::BluetoothRadio, FieldValue::Bool(true));
}

fn painted(s: &State, px: &mut [u32]) {
    let (w, h) = (s.win_w, s.win_h);
    paint(s, &mut PaintBuffer { pixels: px, stride_words: w, width: w, height: h });
    drop(nonos_toolkit::text::watch::take());
}

/// A join of "Home" asked with its passphrase typed, for the next tick.
fn joining(s: &mut State) {
    s.section = Section::Wifi;
    s.wifi_networks[0] = ScanNetwork::new(b"Home", 80, true);
    s.wifi_network_count = 1;
    s.wifi.join_net = s.wifi_networks[0];
    for &c in b"correct-horse" {
        s.wifi_pass.text.push(c);
    }
    s.wifi.pending = Pending::ask(Work::Join, nonos_libc::mk_time_millis());
}

/// Whether the page's Wi-Fi radio reads on, as state/wifi/radio.rs reads it.
fn wifi_on(s: &State) -> bool {
    !matches!(cached_value(s, Field::WifiRadio), FieldValue::Bool(false))
}

/// The Bluetooth device asks for its digits and three are typed.
fn pairing(s: &mut State) {
    s.bt.reach = Reach::Answered;
    s.bt.health = Some(Health { version: VERSION, controller: true });
    s.bt.link = Some(Link { state: SECURING, flags: Link::WAITING | Link::WINDOW, place: 0 });
    assert!(s.bt.took_asked(&Asked::Enter.write()));
    for &c in b"481" {
        s.bt.digits.push(c);
    }
}

/// What Airplane mode left that it should not have: a radio reading on,
/// the page joined, a request, the passphrase, the pairing's question or
/// digits.
fn left_over(s: &State) -> Vec<&'static str> {
    let mut left = Vec::with_capacity(8);
    for (field, name) in [(Field::WifiRadio, "Wi-Fi on"), (Field::BluetoothRadio, "Bluetooth on")] {
        if !matches!(cached_value(s, field), FieldValue::Bool(false)) {
            left.push(name);
        }
    }
    if s.wifi_connect == WifiConnect::Connected || s.wifi.joined_ms.is_some() {
        left.push("Wi-Fi joined");
    }
    if s.wifi.pending != Pending::Idle {
        left.push("Wi-Fi request");
    }
    if s.wifi_pass.active || s.wifi_pass.text.len > 0 {
        left.push("Wi-Fi passphrase");
    }
    if s.bt.asked != Asked::None {
        left.push("Bluetooth question");
    }
    if !s.bt.digits.as_bytes().is_empty() {
        left.push("Bluetooth digits");
    }
    left
}

fn round(s: &mut State, px: &mut [u32], left: &mut Vec<&'static str>, landings: &mut Vec<Landed>) {
    radios_on(s);
    joining(s);
    pairing(s);
    painted(s, px);
    assert_eq!(s.wifi.pending.work(), Some(Work::Join), "a join asked");
    assert!(s.bt.asked != Asked::None && s.wifi_pass.text.len > 0, "mid-pairing, typed");
    took_bool(s, Field::AirplaneMode, true);
    step_wifi(s);
    painted(s, px);
    left.extend(left_over(s));
    // A join out with the worker that comes back joined now is left.
    landings.push(landed(0, wifi_on(s)));
    took_bool(s, Field::AirplaneMode, false);
    step_wifi(s);
    painted(s, px);
}

#[test]
fn fifty_airplane_switches_mid_join_and_pairing_leave_both_radios_down() {
    let mut s = page();
    let mut px = vec![0u32; (s.win_w * s.win_h) as usize];
    // Room for every round first, so the proof's own lists do not grow
    // the heap it measures.
    let mut heap = Vec::with_capacity(ROUNDS);
    let mut left: Vec<&'static str> = Vec::with_capacity(ROUNDS * 8);
    let mut landings = Vec::with_capacity(ROUNDS);
    for _ in 0..ROUNDS {
        round(&mut s, &mut px, &mut left, &mut landings);
        heap.push(LIVE.load(Relaxed));
    }
    let grew = heap[ROUNDS - 1] - heap[0];
    println!("airplane_mid_join: heap grew {grew} B over {ROUNDS} rounds");
    assert!(left.is_empty(), "Airplane mode left {:?}", &left[..left.len().min(4)]);
    assert!(landings.iter().all(|&l| l == Landed::LeftOff), "{landings:?}");
    assert_eq!(grew, 0, "the page's heap grew over {ROUNDS} rounds");
}

/// A join's answer, by its code and the radio as it reads when the answer
/// comes: joined only with the radio on; one that associated after the
/// radio went off is left; a failure is a failure either way.
#[test]
fn a_join_that_lands_after_the_radio_went_off_is_left() {
    assert_eq!(landed(0, true), Landed::Joined);
    assert_eq!(landed(0, false), Landed::LeftOff);
    for code in [-1, -101, 15, i32::MIN] {
        assert_eq!(landed(code, true), Landed::Failed, "{code}");
        assert_eq!(landed(code, false), Landed::Failed, "{code}");
    }
    let apply = include_str!("../../../capsule_settings/src/settings/state/wifi/apply.rs");
    let left = &apply[apply.find("if landed == Landed::LeftOff {").expect("left at once")..];
    let left = &left[..left.find("state.wifi.forget_rejoin();").expect("then the rest")];
    assert!(left.contains("driver.disconnect();"), "{left}");
    assert!(apply.contains("Landed::LeftOff => WifiConnect::Idle,"), "never said joined");
    assert!(
        apply.contains("if joined { Some(nonos_libc::mk_uptime_ms()) } else { None }"),
        "no join time kept"
    );
}
