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

//! A join that goes wrong, in one plain line on the Last join row and how
//! to try again under it: a wrong password, a network that vanished before
//! it was joined, an address that never came, and a network that wants a
//! sign-in on a page of its own (or reaches nothing past itself). Only a
//! join that took keeps its password; any join that failed keeps none.
//! Its golden holds the page joined to a network that wants a sign-in,
//! paged down to the Last join row.

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::widgets::text;
use nonos_wifi_client::ConnectResult;
use settings_screen_proofs::settings::schema::rows::Tone;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::wifi::join_step::{
    NO_ADDRESS, NO_ADDRESS_NOTE, STUCK_MS,
};
use settings_screen_proofs::settings::state::wifi::kinds::WifiConnect;
use settings_screen_proofs::settings::state::wifi::remember::keeps_password;
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::live_net::NO_INTERNET;
use settings_screen_proofs::settings::ui::live_wifi::{
    join, join_note, NOT_FOUND, NOT_FOUND_NOTE, NO_INTERNET_NOTE, SIGN_IN, SIGN_IN_NOTE,
    WRONG_PASSWORD, WRONG_PASSWORD_NOTE,
};
use settings_screen_proofs::settings::ui::note_wrap::note_w;
use settings_screen_proofs::settings::ui::valbuf::ValBuf;
use settings_screen_proofs::wifi::{Lease, NetStatus};

use crate::golden::check;
use crate::power::{general, key, shot};
use nonos_app_skeleton::KEY_PAGE_DOWN;

const HOME: Lease =
    Lease { ip: [192, 168, 1, 23], prefix: 24, gw: [192, 168, 1, 1], dns: [192, 168, 1, 1] };

fn page() -> State {
    let mut s = general(1);
    s.section = Section::Wifi;
    s
}

fn failed(r: ConnectResult) -> State {
    let mut s = page();
    s.wifi_connect = WifiConnect::Failed(r);
    s
}

/// Joined `waited_ms` ago, net_core reading `net`, and reaching nothing
/// past the network when `cut`, wanting a sign-in when `sign_in`.
fn joined(waited_ms: i64, net: NetStatus, cut: bool, sign_in: bool) -> State {
    let mut s = page();
    s.wifi_connect = WifiConnect::Connected;
    s.wifi.joined_ms = Some(nonos_libc::mk_uptime_ms() - waited_ms);
    s.wifi_diag.net = net;
    (s.wifi_diag.no_internet, s.wifi_diag.sign_in) = (cut, sign_in);
    s
}

fn row(s: &State) -> (String, Tone, Option<&'static str>) {
    let mut b = ValBuf::new();
    let tone = join(&mut b, s);
    (String::from(b.as_str()), tone, join_note(s))
}

/// The four, as the row and the note under it say them, each a warning
/// with how to try again, and each value whole in its half of the row.
pub fn each_reads_one_plain_line_and_how_to_try_again() {
    let bound = NetStatus::Bound { lease: HOME, port: 2 };
    let cases = [
        (
            failed(ConnectResult { code: -6, sent: 4, eapol: 2, ..Default::default() }),
            WRONG_PASSWORD,
            WRONG_PASSWORD_NOTE,
        ),
        (failed(ConnectResult { code: -2, ..Default::default() }), NOT_FOUND, NOT_FOUND_NOTE),
        (
            joined(STUCK_MS, NetStatus::Unbound { port: 2 }, false, false),
            NO_ADDRESS,
            NO_ADDRESS_NOTE,
        ),
        (joined(1_000, bound, true, true), SIGN_IN, SIGN_IN_NOTE),
        (joined(1_000, bound, true, false), NO_INTERNET, NO_INTERNET_NOTE),
    ];
    let half = note_w(page().win_w) / 2;
    let px = scale().font(TextRole::Body.px());
    for (s, value, note) in cases {
        assert_eq!(row(&s), (value.into(), Tone::Warn, Some(note)));
        assert!(note.contains("tries again"), "{note}");
        let w = text::width(value, px);
        assert!(w <= half, "{value:?} is {w} px, the value has {half}");
    }
    // Reaching the internet, the row is plainly connected, with nothing under.
    assert_eq!(row(&joined(1_000, bound, false, false)), ("Connected".into(), Tone::Ok, None));
}

/// A failed join keeps no password, whatever it failed on; a join that took
/// keeps it only with remembering on, address or none, internet or none.
pub fn only_a_join_that_took_keeps_its_password() {
    for code in [-14, -10, -9, -6, -5, -2, -1] {
        assert!(!keeps_password(code, true), "{code}");
    }
    assert!(keeps_password(0, true));
    assert!(!keeps_password(0, false), "not asked to remember");
    let worker = include_str!("../../../capsule_settings/src/settings/state/wifi/worker_run.rs");
    assert!(
        worker.contains("keeps_password(result.code, *keep).then("),
        "the worker asks the rule"
    );
}

/// Held in the Power test: the text size is one setting for the process.
pub fn sign_in_matches_its_golden() {
    each_reads_one_plain_line_and_how_to_try_again();
    only_a_join_that_took_keeps_its_password();
    let bound = NetStatus::Bound { lease: HOME, port: 2 };
    // Paged down by keyboard, so the Last join row and its note are whole.
    let mut s = joined(1_000, bound, true, true);
    key(&mut s, KEY_PAGE_DOWN);
    check("settings_wifi_sign_in_usual", &shot(&s));
}
