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

//! Wi-Fi and Bluetooth switched off and on fifty times in quick succession
//! from the Settings page, with the page in the middle of things each time:
//! a passphrase being typed and a scan asked on Wi-Fi, digits being typed
//! for a pairing on Bluetooth. Each switch goes through what the page does
//! once the store has taken it (`took_bool`). After every switch off
//! nothing is left asked, typed or waiting, and over the fifty rounds the
//! heap the page holds does not grow. Its own binary, for its allocator:
//! every allocation of the process is counted.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::time::Instant;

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
use settings_screen_proofs::settings::state::wifi::pending::{Pending, Work};
use settings_screen_proofs::settings::state::wifi::step::step_wifi;
use settings_screen_proofs::settings::state::{state_new, State};

const ROUNDS: usize = 50;

fn page() -> State {
    let mut s = state_new();
    (s.win_w, s.win_h) = (928, 593);
    s
}

/// Paint the page, then empty the text watch, which this proof crate turns
/// on and which keeps what it saw cut until asked: it is not the page's.
fn painted(s: &State, px: &mut [u32]) {
    let (w, h) = (s.win_w, s.win_h);
    paint(s, &mut PaintBuffer { pixels: px, stride_words: w, width: w, height: h });
    drop(nonos_toolkit::text::watch::take());
}

/// The Wi-Fi page mid-way: five networks listed, a passphrase being typed
/// for one, and a scan asked that no tick has run yet.
fn busy_wifi(s: &mut State) {
    s.section = Section::Wifi;
    for (i, name) in
        [b"Home".as_slice(), b"Office", b"Bakery", b"Attic", b"Neighbour"].iter().enumerate()
    {
        s.wifi_networks[i] = ScanNetwork::new(name, 40 + i as u8 * 10, true);
    }
    s.wifi_network_count = 5;
    s.wifi_pass.active = true;
    for &c in b"correct-horse" {
        s.wifi_pass.text.push(c);
    }
    s.wifi.pending = Pending::ask(Work::Scan, nonos_libc::mk_time_millis());
}

/// The Bluetooth page mid-way: the device asks for its digits and three
/// are typed.
fn busy_bt(s: &mut State) {
    s.section = Section::Bluetooth;
    s.bt.reach = Reach::Answered;
    s.bt.health = Some(Health { version: VERSION, controller: true });
    s.bt.link = Some(Link { state: SECURING, flags: Link::WAITING | Link::WINDOW, place: 0 });
    assert!(s.bt.took_asked(&Asked::Enter.write()));
    for &c in b"481" {
        s.bt.digits.push(c);
    }
}

/// What is left on the page that an off radio cannot finish: Wi-Fi's
/// passphrase field and what is in it, a request asked or out, and the
/// Bluetooth question and digits.
fn left_over(s: &State) -> Vec<&'static str> {
    let mut left = Vec::with_capacity(8);
    if s.wifi_pass.active
        || s.wifi_pass.text.len > 0
        || s.wifi_pass.text.bytes.iter().any(|&b| b != 0)
    {
        left.push("Wi-Fi passphrase");
    }
    if s.wifi.pending != Pending::Idle {
        left.push("Wi-Fi request");
    }
    if s.wifi_network_count != 0 {
        left.push("Wi-Fi networks");
    }
    if s.bt.asked != Asked::None {
        left.push("Bluetooth question");
    }
    if !s.bt.digits.as_bytes().is_empty() {
        left.push("Bluetooth digits");
    }
    left
}

/// One round: Wi-Fi switched off with a passphrase typed and a scan asked,
/// Bluetooth switched off with digits typed, then both back on, with the
/// page ticked and painted between. What an off radio left is noted.
fn round(s: &mut State, px: &mut [u32], left: &mut Vec<&'static str>) {
    busy_wifi(s);
    took_bool(s, Field::WifiRadio, false);
    step_wifi(s);
    painted(s, px);
    busy_bt(s);
    took_bool(s, Field::BluetoothRadio, false);
    painted(s, px);
    left.extend(left_over(s));
    took_bool(s, Field::WifiRadio, true);
    took_bool(s, Field::BluetoothRadio, true);
    step_wifi(s);
    painted(s, px);
}

/// The same through Airplane mode: one switch for both radios.
fn airplane_round(s: &mut State, px: &mut [u32], left: &mut Vec<&'static str>) {
    busy_wifi(s);
    busy_bt(s);
    took_bool(s, Field::AirplaneMode, true);
    step_wifi(s);
    painted(s, px);
    left.extend(left_over(s));
    took_bool(s, Field::AirplaneMode, false);
    step_wifi(s);
    painted(s, px);
}

#[test]
fn fifty_quick_switches_leave_nothing_behind_and_hold_the_heap() {
    for (name, each) in [
        ("each radio", round as fn(&mut State, &mut [u32], &mut Vec<&'static str>)),
        ("Airplane mode", airplane_round),
    ] {
        let mut s = page();
        let mut px = vec![0u32; (s.win_w * s.win_h) as usize];
        // Room for every round first, so the proof's own lists do not grow
        // the heap it measures.
        let mut heap = Vec::with_capacity(ROUNDS);
        let mut left: Vec<&'static str> = Vec::with_capacity(ROUNDS * 8);
        let t = Instant::now();
        for _ in 0..ROUNDS {
            each(&mut s, &mut px, &mut left);
            heap.push(LIVE.load(Relaxed));
        }
        let per = t.elapsed().as_secs_f64() * 1e3 / ROUNDS as f64;
        let grew = heap[ROUNDS - 1] - heap[0];
        println!(
            "radio_toggle, {name}: {per:.2} ms a round; heap grew {grew} B over {ROUNDS} rounds"
        );
        assert!(left.is_empty(), "{name}: an off radio left {:?}", &left[..left.len().min(4)]);
        assert_eq!(grew, 0, "{name}: the page's heap grew over {ROUNDS} rounds");
    }
}
