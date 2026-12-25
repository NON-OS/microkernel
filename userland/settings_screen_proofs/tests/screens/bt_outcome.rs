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
//! How a pairing from the Bluetooth page came out, in words a person can
//! act on: a device paired ("Paired"), a number to compare or a wait on the
//! device left unanswered for 30 s ("No answer in 30 s; P to try again"),
//! and under a failed pairing how to try again. Its goldens hold the page
//! paired and timed out at the usual text.

use nonos_bt_proto::ops::{READY, SECURING};
use nonos_bt_proto::{Asked, Bond, Failed, Health, Link, Name, VERSION};
use nonos_policy_proto::Field;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::widgets::text;
use settings_screen_proofs::bluetooth::panel::outcome::*;
use settings_screen_proofs::bluetooth::panel::Reach;
use settings_screen_proofs::settings::schema::rows::{BtLive, Live, Tone};
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::{store_value, FieldValue, State};
use settings_screen_proofs::settings::ui::live_bt::bt;
use settings_screen_proofs::settings::ui::live_value::note;
use settings_screen_proofs::settings::ui::note_wrap::note_w;
use settings_screen_proofs::settings::ui::valbuf::ValBuf;

use crate::golden::check;
use crate::power::{general, key, shot};

fn page(state: u8, flags: u8) -> State {
    let mut s = general(1);
    s.section = Section::Bluetooth;
    store_value(&mut s, Field::BluetoothRadio, FieldValue::Bool(true));
    s.bt.reach = Reach::Answered;
    s.bt.health = Some(Health { version: VERSION, controller: true });
    s.bt.link = Some(Link { state, flags: flags | Link::SCANNING, place: 0 });
    s
}

fn read(s: &State, which: BtLive) -> (String, Tone) {
    let mut b = ValBuf::new();
    let tone = bt(&mut b, s, which);
    (String::from(b.as_str()), tone)
}

/// The window this page opened paired a keyboard, now linked, and has shut.
/// It gave a long name with a mark that turns text round: the row shows it
/// made safe and cut at a word.
fn paired() -> State {
    let mut s = page(READY, Link::KEYBOARD);
    (s.bt.paired, s.bt.window_closed) = (true, true);
    let kb = [0x11, 0x22, 0x33, 0x44, 0x55, 0xc6];
    s.bt.bonds[0] = Bond {
        kind: 1,
        addr: kb,
        authenticated: true,
        linked: true,
        name: Name::new("\u{202E}Desk keyboard by the window seat".as_bytes()),
    };
    s.bt.bond_count = 1;
    s
}

/// A number to compare, shown 30 s with no Y or N.
fn timed_out() -> State {
    let mut s = page(SECURING, Link::WINDOW | Link::WAITING);
    assert!(s.bt.took_asked(&Asked::Confirm(271_828).write()));
    s.bt.asked_from_ms = Some(nonos_libc::mk_uptime_ms() - ASK_STUCK_MS);
    s
}

fn each_outcome_reads_on_its_row() {
    let s = paired();
    assert_eq!(read(&s, BtLive::Failed), (PAIRED.into(), Tone::Ok));
    assert_eq!(read(&s, BtLive::Window), (PAIRED_ANOTHER.into(), Tone::Ok));
    let s = timed_out();
    assert_eq!(read(&s, BtLive::Asked), (STUCK.into(), Tone::Warn));
    let mut fresh = timed_out();
    fresh.bt.asked_from_ms = Some(nonos_libc::mk_uptime_ms() - ASK_STUCK_MS + 1_000);
    assert_eq!(read(&fresh, BtLive::Asked).0, "Does it show 271828? Y or N");
    let mut failed = page(READY, 0);
    let lost = Failed { reason: 0x08, by_peer: false, lost: true };
    assert!(failed.bt.took_failed(&Failed::write(Some(lost))));
    assert_eq!(note(&failed, Live::Bt(BtLive::Failed)), Some(TRY_AGAIN));
    assert_eq!(note(&paired(), Live::Bt(BtLive::Failed)), None, "nothing to retry");
}

/// Each new line whole in the half of the row a value has at the usual text.
fn outcome_lines_fit() {
    let half = note_w(general(1).win_w) / 2;
    let px = scale().font(TextRole::Body.px());
    for line in [PAIRED, PAIRED_ANOTHER, STUCK] {
        let w = text::width(line, px);
        assert!(w <= half, "{line:?} is {w} px, the value has {half}");
    }
}

/// Held in the Power test: the text size is one setting for the process.
pub fn a_pairing_says_how_it_came_out() {
    each_outcome_reads_on_its_row();
    outcome_lines_fit();
    let mut s = paired();
    key(&mut s, nonos_app_skeleton::KEY_PAGE_DOWN);
    check("settings_bt_paired_usual", &shot(&s));
    let mut s = timed_out();
    key(&mut s, nonos_app_skeleton::KEY_PAGE_DOWN);
    check("settings_bt_timed_out_usual", &shot(&s));
}
