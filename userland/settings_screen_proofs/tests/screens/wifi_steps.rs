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

//! A join from the Wi-Fi page says each step on its Last join row, in words
//! a person can follow: Connecting while the driver joins and checks the
//! password, Getting an address once it has joined, then Connected. A step
//! that waits too long says what to do: no answer past the driver's own
//! 30 s budget, no address 30 s after joining, or at once when DHCP says it
//! got none. Its goldens hold the page connecting, getting an address and
//! with no address.

use nonos_toolkit::font::ttf::text_scale;
use settings_screen_proofs::settings::schema::rows::Tone;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::wifi::join_step::*;
use settings_screen_proofs::settings::state::wifi::kinds::WifiConnect;
use settings_screen_proofs::settings::state::wifi::pending::{Pending, Work};
use settings_screen_proofs::settings::state::wifi::step_said::{line, news};
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::live_wifi::{join, join_note};
use settings_screen_proofs::settings::ui::valbuf::ValBuf;
use settings_screen_proofs::wifi::{Lease, NetStatus};

use crate::golden::check;
use crate::power::{general, shot};

const HOME: Lease =
    Lease { ip: [192, 168, 1, 23], prefix: 24, gw: [192, 168, 1, 1], dns: [192, 168, 1, 1] };

fn now() -> i64 {
    nonos_libc::mk_uptime_ms()
}

fn page() -> State {
    let mut s = general(1);
    s.section = Section::Wifi;
    s
}

/// A join out with the driver for `waited_ms`.
fn out(waited_ms: i64) -> State {
    let mut s = page();
    s.wifi.pending = Pending::Out(Work::Join);
    s.wifi.join_out_ms = Some(now() - waited_ms);
    s
}

/// Joined `waited_ms` ago, net_core reading `net`.
fn joined(waited_ms: i64, net: NetStatus) -> State {
    let mut s = page();
    s.wifi_connect = WifiConnect::Connected;
    s.wifi.joined_ms = Some(now() - waited_ms);
    s.wifi_diag.net = net;
    s
}

/// The Last join row: its value, tone and the note under it.
fn row(s: &State) -> (String, Tone, Option<&'static str>) {
    let mut b = ValBuf::new();
    let tone = join(&mut b, s);
    (String::from(b.as_str()), tone, join_note(s))
}

fn the_row_follows_each_step() {
    let connecting = row(&out(1_000));
    assert_eq!(connecting, (CONNECTING.into(), Tone::Idle, Some(CONNECTING_NOTE)));
    // The driver's own budget is 30 s; its answer has a grace after it.
    assert_eq!(row(&out(STUCK_MS)).0, CONNECTING, "still within the grace");
    let silent = row(&out(STUCK_MS + ANSWER_GRACE_MS));
    assert_eq!(silent, (NO_ANSWER.into(), Tone::Warn, Some(NO_ANSWER_NOTE)));
    let asking = row(&joined(1_000, NetStatus::Unbound { port: 2 }));
    assert_eq!(asking, (ADDRESS.into(), Tone::Idle, Some(ADDRESS_NOTE)));
    let none = row(&joined(STUCK_MS, NetStatus::Unbound { port: 2 }));
    assert_eq!(none, (NO_ADDRESS.into(), Tone::Warn, Some(NO_ADDRESS_NOTE)));
    let refused = row(&joined(1_000, NetStatus::NoLease { port: 2 }));
    assert_eq!(refused.0, NO_ADDRESS, "DHCP gave none: said at once");
    let up = row(&joined(1_000, NetStatus::Bound { lease: HOME, port: 2 }));
    assert_eq!(up, (CONNECTED.into(), Tone::Ok, None));
}

fn steps_in_order() {
    let unbound = NetStatus::Unbound { port: 0 };
    assert_eq!(join_step(None, None, &unbound, 0), None, "no join from this page");
    assert_eq!(join_step(Some(0), Some(0), &unbound, 1), Some(JoinStep::Connecting), "out first");
    let bound = NetStatus::Bound { lease: HOME, port: 1 };
    assert_eq!(join_step(None, Some(0), &bound, 1), Some(JoinStep::Connected));
    for step in [JoinStep::NoAnswer, JoinStep::NoAddress] {
        assert!(stuck(step) && step_note(step).is_some(), "{step:?} says what to do");
    }
    assert!(!stuck(JoinStep::Connecting) && !stuck(JoinStep::Address));
}

/// Each step on serial as the row says it, and once: a page ticked again
/// with the step unchanged says nothing more.
fn each_step_said_once() {
    let said = |step| String::from_utf8(line(step).bytes().to_vec()).expect("words");
    assert_eq!(
        said(JoinStep::NoAnswer),
        "[SETTINGS] Wi-Fi: Last join: No answer. None in 30 seconds; turn Wi-Fi off and on, then retry\n"
    );
    assert_eq!(said(JoinStep::Connected), "[SETTINGS] Wi-Fi: Last join: Connected\n");
    for step in [JoinStep::Connecting, JoinStep::Address, JoinStep::NoAddress] {
        let words =
            format!("Last join: {}. {}\n", step_value(step), step_note(step).expect("a note"));
        assert!(said(step).ends_with(&words), "{step:?} whole on one line");
    }
    let mut s = out(1_000);
    assert_eq!(news(&mut s), Some(JoinStep::Connecting));
    assert_eq!(news(&mut s), None, "said once");
    s.wifi.join_out_ms = Some(now() - STUCK_MS - ANSWER_GRACE_MS);
    assert_eq!(news(&mut s), Some(JoinStep::NoAnswer), "the stuck step is said");
    assert_eq!(news(&mut s), None);
    s.wifi.pending = Pending::Idle;
    assert_eq!(news(&mut s), None, "no join from this page: nothing said");
}

/// Held in the Power test: the text size is one setting for the process.
pub fn a_join_says_each_step_and_matches_its_goldens() {
    steps_in_order();
    the_row_follows_each_step();
    each_step_said_once();
    check("settings_wifi_step_connecting_usual", &shot(&out(1_000)));
    check(
        "settings_wifi_step_address_usual",
        &shot(&joined(1_000, NetStatus::Unbound { port: 2 })),
    );
    check(
        "settings_wifi_step_no_address_usual",
        &shot(&joined(STUCK_MS, NetStatus::Unbound { port: 2 })),
    );
    text_scale::set_steps(1);
}
