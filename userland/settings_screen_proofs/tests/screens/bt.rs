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

//! Pairing on the Bluetooth page by keyboard alone, and what it says when a
//! pairing fails: the digits a device shows typed with the number keys, a
//! wrong passkey, a device lost mid-pairing and one that would not pair,
//! each said plainly with how to try again and nothing left asked. Its
//! goldens hold the page typing a passkey at the largest text, and at the
//! usual a device lost, Bluetooth off, a device asking that its digits be
//! checked, a wrong passkey and a refusal (at the largest, a long value
//! wraps onto a second line).
//! What the last scan, pair or forget came to is read on its own row.

use nonos_app_skeleton::{KEY_BACKSPACE, KEY_PAGE_DOWN};
use nonos_bt_proto::ops::{E_BUSY, E_OK, IDLE, OP_FORGET, OP_SCAN, SCANNING, SECURING};
use nonos_bt_proto::{Asked, Failed, Health, Link, VERSION};
use nonos_policy_proto::Field;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::widgets::text;
use settings_screen_proofs::bluetooth::panel::outcome::TRY_AGAIN;
use settings_screen_proofs::bluetooth::panel::{failed_line, status, Reach, Request};
use settings_screen_proofs::settings::schema::rows::BtLive;
use settings_screen_proofs::settings::schema::rows::Live;
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::power_radio::{BT_SAVING, SAVING_OFF, WIFI_SAVING};
use settings_screen_proofs::settings::state::wifi::refusal::{RADIO_OFF, SWITCH_OFF};
use settings_screen_proofs::settings::state::{store_value, FieldValue, State};
use settings_screen_proofs::settings::ui::live_bt::{bt, bt_pill, RADIO_OFF as BT_RADIO_OFF};
use settings_screen_proofs::settings::ui::live_value::note;
use settings_screen_proofs::settings::ui::note_wrap::note_w;
use settings_screen_proofs::settings::ui::valbuf::ValBuf;

use crate::golden::check;
use crate::power::{general, key, shot};

/// The Bluetooth page with the switch on, a controller up, a pairing window
/// open, and the link at `state` with `flags`.
fn bluetooth(step: u8, state: u8, flags: u8) -> State {
    let mut s = general(step);
    s.section = Section::Bluetooth;
    store_value(&mut s, Field::BluetoothRadio, FieldValue::Bool(true));
    s.bt.reach = Reach::Answered;
    s.bt.health = Some(Health { version: VERSION, controller: true });
    s.bt.link = Some(Link { state, flags: flags | Link::WINDOW | Link::SCANNING, place: 0 });
    s
}

/// A device that asks for the digits it shows: typed with the number keys,
/// one taken back with Backspace, and the row shows each as it is typed.
fn typing(step: u8) -> State {
    let mut s = bluetooth(step, SECURING, Link::WAITING);
    assert!(s.bt.took_asked(&Asked::Enter.write()));
    for code in [b'4', b'8', b'1', b'9'].map(u32::from) {
        key(&mut s, code);
    }
    key(&mut s, KEY_BACKSPACE);
    key(&mut s, u32::from(b'5'));
    assert_eq!(s.bt.digits.as_bytes(), b"4815", "typed by keyboard");
    s
}

/// A device that went out of range mid-pairing, as FAILED tells it, the
/// pane paged down by keyboard to the pairing card.
fn lost(step: u8) -> State {
    let mut s = bluetooth(step, SCANNING, 0);
    assert!(s.bt.took_failed(&Failed::write(Some(GONE))));
    key(&mut s, KEY_PAGE_DOWN);
    s
}

const GONE: Failed = Failed { reason: 0x08, by_peer: false, lost: true };

/// The device saw other digits than those shown: a wrong passkey.
const MISMATCH: Failed = Failed { reason: 0x04, by_peer: true, lost: false };

/// The device would not pair with this host: Pairing Not Supported.
const REFUSED: Failed = Failed { reason: 0x05, by_peer: true, lost: false };

/// A failed pairing as FAILED tells it, after the device asked for digits
/// when `asked`, the pane paged down by keyboard to the pairing card.
fn failed(f: Failed, asked: bool) -> State {
    let mut s = bluetooth(1, SCANNING, 0);
    if asked {
        assert!(s.bt.took_asked(&Asked::Show(123_456).write()));
        assert!(s.bt.took_asked(&Asked::None.write()));
    }
    assert!(s.bt.took_failed(&Failed::write(Some(f))));
    key(&mut s, KEY_PAGE_DOWN);
    s
}

/// A wrong passkey, a device gone out of range and one that would not pair
/// each read on Last pairing as what happened, with how to try again under
/// it, the Asks row back to asking nothing and no device listed paired.
fn each_failure_says_what_happened_and_offers_to_try_again() {
    let read = |s: &State, which: BtLive| {
        let mut b = ValBuf::new();
        bt(&mut b, s, which);
        String::from(b.as_str())
    };
    let nothing_asked = read(&bluetooth(1, SCANNING, 0), BtLive::Asked);
    for (f, asked, said) in [
        (MISMATCH, true, "Failed: the passkey was wrong"),
        (GONE, false, "Lost: out of range or switched off"),
        (REFUSED, false, "Refused: the device would not pair"),
    ] {
        let s = failed(f, asked);
        assert_eq!(read(&s, BtLive::Failed), said);
        assert_eq!(note(&s, Live::Bt(BtLive::Failed)), Some(TRY_AGAIN), "{said}");
        assert_eq!(read(&s, BtLive::Asked), nothing_asked, "{said}");
        assert_eq!(s.bt.bond_count, 0, "{said}");
    }
    assert_eq!(TRY_AGAIN, "Press P to try again");
}

/// Every line a failed pairing can read, each within the half of the row the
/// toolkit gives a value at the usual text, so none is cut there.
fn failure_lines_fit() {
    let s = general(1);
    let half = note_w(s.win_w) / 2;
    let px = scale().font(TextRole::Body.px());
    for reason in 0..=0xff {
        for (by_peer, lost) in [(false, false), (true, false), (false, true)] {
            for passkey in [false, true] {
                let line = failed_line(Failed { reason, by_peer, lost }, passkey);
                let line = [line.0, line.1].concat();
                let w = text::width(&line, px);
                assert!(w <= half, "{line:?} is {w} px, the value has {half}");
            }
        }
    }
}

/// What the Wi-Fi and Bluetooth pages say with a radio off, and how to
/// turn it on, and what each does on a low battery, each whole in its value
/// at the usual text.
fn radio_off_lines_fit() {
    let half = note_w(general(1).win_w) / 2;
    let px = scale().font(TextRole::Body.px());
    let mut off = bluetooth(1, IDLE, 0);
    off.bt.link = Some(Link { state: IDLE, flags: 0, place: 0 });
    let bt_off = status(&off.bt).0;
    assert_eq!(bt_off, "Off; S turns it on");
    for line in [SWITCH_OFF, RADIO_OFF, bt_off, SAVING_OFF, WIFI_SAVING, BT_SAVING] {
        let w = text::width(line, px);
        assert!(w <= half, "{line:?} is {w} px, the value has {half}");
    }
}

/// The Last action row reads what the last scan, pair or forget came to,
/// refused or done, and "--" before one.
fn last_action_reads_what_came_of_it() {
    let read = |s: &State| {
        let mut b = ValBuf::new();
        bt(&mut b, s, BtLive::Notice);
        String::from(b.as_str())
    };
    let mut s = bluetooth(1, SCANNING, 0);
    assert_eq!(read(&s), "--");
    s.bt.did(&Request::new(OP_SCAN, &[1]), E_OK, 0);
    assert_eq!(read(&s), "Scanning for keyboards and mice");
    s.bt.did(&Request::new(OP_SCAN, &[0]), E_BUSY, 0);
    assert_eq!(read(&s), "Bluetooth is busy. Try again");
    s.bt.did(&Request::new(OP_FORGET, &[]), E_OK, 0);
    assert_eq!(read(&s), "Forgotten. Pair it again to use it");
}

/// The Bluetooth switch off: the controller row says the radio is down and
/// sent nothing, whatever the service last said, and the badge reads Off.
fn the_switch_off_reads_on_every_row() {
    let read = |s: &State, which: BtLive| {
        let mut b = ValBuf::new();
        bt(&mut b, s, which);
        String::from(b.as_str())
    };
    let mut s = bluetooth(1, SCANNING, 0);
    assert_eq!(read(&s, BtLive::Controller), "Controller ready");
    assert_eq!(bt_pill(&s).0.as_str(), "On");
    store_value(&mut s, Field::BluetoothRadio, FieldValue::Bool(false));
    assert_eq!(read(&s, BtLive::Controller), BT_RADIO_OFF);
    assert_eq!(read(&s, BtLive::Status), "Off");
    assert_eq!(bt_pill(&s).0.as_str(), "Off");
    for k in [b's', b'p'] {
        s.bt.notice = None;
        key(&mut s, u32::from(k));
        assert_eq!(read(&s, BtLive::Notice), "Bluetooth is off. Turn it on first");
    }
    let w = text::width(BT_RADIO_OFF, scale().font(TextRole::Body.px()));
    assert!(w <= note_w(s.win_w) / 2, "{BT_RADIO_OFF:?} is {w} px");
}

/// Held in the Power test: the text size is one setting for the process.
pub fn pairing_by_keyboard_matches_its_goldens() {
    last_action_reads_what_came_of_it();
    each_failure_says_what_happened_and_offers_to_try_again();
    failure_lines_fit();
    radio_off_lines_fit();
    the_switch_off_reads_on_every_row();
    check("settings_bt_typing_largest", &shot(&typing(text_scale::step_count() - 1)));
    check("settings_bt_lost_usual", &shot(&lost(1)));
    let mut off = bluetooth(1, IDLE, 0);
    off.bt.link = Some(Link { state: IDLE, flags: 0, place: 0 });
    check("settings_bt_off_usual", &shot(&off));
    store_value(&mut off, Field::BluetoothRadio, FieldValue::Bool(false));
    check("settings_bt_radio_off_usual", &shot(&off));
    let mut confirm = bluetooth(1, SECURING, Link::WAITING);
    assert!(confirm.bt.took_asked(&Asked::Confirm(271_828).write()));
    key(&mut confirm, KEY_PAGE_DOWN);
    check("settings_bt_confirm_usual", &shot(&confirm));
    check("settings_bt_wrong_passkey_usual", &shot(&failed(MISMATCH, true)));
    check("settings_bt_refused_usual", &shot(&failed(REFUSED, false)));
    text_scale::set_steps(1);
}
