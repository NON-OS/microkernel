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

//! A Wi-Fi join that failed reads in the panel as what it is, in words a
//! person can act on: a wrong password says so and to check it, a network
//! out of range that it was not found, each with how to try again. The
//! passphrase typed for it is wiped the moment the join is handed off, so
//! no line after it can show it.

use nonos_wifi_client::{ConnectResult, Link, LinkEnded, ScanNetwork};
use settings_screen_proofs::settings::schema::rows::Tone;
use settings_screen_proofs::settings::state::state_new;
use settings_screen_proofs::settings::state::wifi::join::join_now;
use settings_screen_proofs::settings::state::wifi::kinds::WifiConnect;
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::live_wifi::{
    join, join_note, NET_GONE, NET_GONE_NOTE, NOT_FOUND, NOT_FOUND_NOTE, WEAK_UNHEARD,
    WRONG_PASSWORD, WRONG_PASSWORD_NOTE,
};
use settings_screen_proofs::settings::ui::valbuf::ValBuf;

const TYPED: &str = "correct-horse-staple";

/// A panel whose passphrase was typed and whose join was handed off, then
/// answered with `r`.
fn after_join(r: ConnectResult) -> State {
    let mut s = state_new();
    s.wifi_pass.active = true;
    for c in TYPED.bytes() {
        s.wifi_pass.text.push(c);
    }
    join_now(&mut s);
    s.wifi_connect = WifiConnect::Failed(r);
    s
}

/// What the row says of the failed join, the note under it, and its tone.
fn said(s: &State) -> (String, String, Tone) {
    let mut b = ValBuf::new();
    let tone = join(&mut b, s);
    let note = join_note(s).expect("what to do, under the row").to_string();
    (b.as_str().to_string(), note, tone)
}

/// The note under the row, which says how to try again or why.
fn line(s: &State) -> (String, Tone) {
    let (_, note, tone) = said(s);
    (note, tone)
}

#[test]
fn a_wrong_password_says_so_and_to_check_it() {
    // The handshake ran (frames went both ways), and the access point dropped
    // it; the access point said the check failed; WPA3 refused the password.
    for r in [
        ConnectResult { code: -6, sent: 4, eapol: 2, ..Default::default() },
        ConnectResult { code: -6, ap_code: 15, sent: 4, eapol: 2, ..Default::default() },
        ConnectResult { code: -10, sent: 4, akm: 8, ..Default::default() },
    ] {
        let (value, note, tone) = said(&after_join(r));
        assert_eq!((value.as_str(), note.as_str()), (WRONG_PASSWORD, WRONG_PASSWORD_NOTE));
        assert!(tone == Tone::Warn);
    }
    assert!(WRONG_PASSWORD_NOTE.contains("tries again"));
}

#[test]
fn a_network_out_of_range_says_it_was_not_found() {
    let s = after_join(ConnectResult { code: -2, ..Default::default() });
    let (value, note, _) = said(&s);
    assert_eq!((value.as_str(), note.as_str()), (NOT_FOUND, NOT_FOUND_NOTE));
    assert!(NOT_FOUND_NOTE.contains("tries again"));
}

#[test]
fn the_typed_passphrase_is_gone_once_the_join_is_handed_off() {
    for code in [-2, -6, -10] {
        let s = after_join(ConnectResult { code, sent: 4, eapol: 2, ..Default::default() });
        assert!(!s.wifi_pass.active && !s.wifi_pass.shown, "{code}");
        assert_eq!(s.wifi_pass.text.len, 0, "{code}");
        assert!(s.wifi_pass.text.bytes.iter().all(|&b| b == 0), "{code}: wiped, not only emptied");
        let (said, _) = line(&s);
        assert!(!said.contains(TYPED) && !said.contains("correct"), "{code}: {said}");
    }
}

/// A panel on the Wi-Fi page with a passphrase typed, not yet joined.
fn typing() -> State {
    let mut s = state_new();
    settings_screen_proofs::settings::state::set_section::set_section(
        &mut s,
        settings_screen_proofs::settings::section::Section::Wifi,
    );
    s.wifi_pass.active = true;
    for c in TYPED.bytes() {
        s.wifi_pass.text.push(c);
    }
    s
}

fn closed_and_wiped(s: &State, why: &str) {
    assert!(!s.wifi_pass.active && !s.wifi_pass.shown, "{why}: the field is closed");
    assert_eq!(s.wifi_pass.text.len, 0, "{why}");
    assert!(s.wifi_pass.text.bytes.iter().all(|&b| b == 0), "{why}: wiped, not only emptied");
}

/*
 * A passphrase is held only while its field is in view and the window has
 * the keyboard: leaving the Wi-Fi page, or the window losing the keyboard,
 * closes the field and wipes what was typed. The keyboard coming back
 * changes nothing.
 */
#[test]
fn leaving_the_page_or_losing_the_keyboard_wipes_the_passphrase() {
    use settings_screen_proofs::settings::event::on_focus;
    use settings_screen_proofs::settings::section::Section;
    use settings_screen_proofs::settings::state::set_section::set_section;
    for page in [Section::Network, Section::Bluetooth, Section::General] {
        let mut s = typing();
        set_section(&mut s, page);
        closed_and_wiped(&s, "left the Wi-Fi page");
    }
    let mut s = typing();
    on_focus(&mut s, true);
    assert!(s.wifi_pass.active && s.wifi_pass.text.len == TYPED.len(), "gaining it keeps it");
    on_focus(&mut s, false);
    closed_and_wiped(&s, "the window lost the keyboard");
}

/// A joined panel whose driver reads its link as `associated` or not, the
/// link last ended as `ended`.
pub fn joined_then(associated: bool, ended: LinkEnded) -> State {
    let mut s = state_new();
    s.wifi_connect = WifiConnect::Connected;
    let mut link = Link::default();
    (link.associated, link.ended) = (associated, ended);
    s.wifi.link = Some(link);
    s
}

fn row(s: &State) -> (String, Tone, Option<&'static str>) {
    let mut b = ValBuf::new();
    let tone = join(&mut b, s);
    (b.as_str().to_string(), tone, join_note(s))
}

#[test]
fn a_network_that_goes_away_after_joining_says_so() {
    let (value, tone, note) = row(&joined_then(false, LinkEnded::Lost));
    assert_eq!(value, NET_GONE);
    assert!(tone == Tone::Warn);
    assert_eq!(note, Some(NET_GONE_NOTE));
    // Still up, or back up after the driver rejoined it: joined, nothing under.
    let (value, tone, note) = row(&joined_then(true, LinkEnded::No));
    assert_eq!((value.as_str(), note), ("Joined", None));
    assert!(tone == Tone::Idle);
    // Before the driver is read, the join's own answer stands.
    let mut s = joined_then(false, LinkEnded::Lost);
    s.wifi.link = None;
    assert_eq!(row(&s).0, "Joined");
}

#[test]
fn a_weak_network_not_heard_says_to_move_closer() {
    let not_heard = |signal| {
        let mut s = after_join(ConnectResult { code: -2, ..Default::default() });
        s.wifi.join_net = ScanNetwork::new(b"Station Cafe", signal, true);
        line(&s).0
    };
    assert_eq!(not_heard(10), WEAK_UNHEARD);
    assert_eq!(not_heard(25), WEAK_UNHEARD);
    // Heard well when scanned, or with no signal given: the driver's reason.
    assert_eq!(not_heard(26), NOT_FOUND_NOTE);
    assert_eq!(not_heard(0), NOT_FOUND_NOTE);
    // Weak, but heard and refused: the refusal is the reason.
    let mut s = after_join(ConnectResult { code: -6, sent: 4, eapol: 2, ..Default::default() });
    s.wifi.join_net = ScanNetwork::new(b"Station Cafe", 10, true);
    assert_eq!(line(&s).0, WRONG_PASSWORD_NOTE);
}

/*
 * The Wi-Fi card's badge says the card is off when the computer's own radio
 * switch has it off, as the Status row does, though Wi-Fi is on in
 * Settings; with the switch on it says the setting.
 */
#[test]
fn the_radio_badge_follows_the_radio_switch() {
    use settings_screen_proofs::settings::schema::blocks::WIFI;
    use settings_screen_proofs::settings::state::{store_value, FieldValue};
    use settings_screen_proofs::settings::ui::card_pill::{block_pill, SWITCHED_OFF};
    let badge = |on: bool, switch_off: bool| {
        let mut s = state_new();
        store_value(&mut s, nonos_policy_proto::Field::WifiRadio, FieldValue::Bool(on));
        s.wifi_diag.radio_switch_off = switch_off;
        let (v, tone) = block_pill(&s, &WIFI[0]).expect("the Wi-Fi card has a badge");
        (v.as_str().to_string(), tone)
    };
    let (said, tone) = badge(true, true);
    assert_eq!(said, SWITCHED_OFF);
    assert!(tone == Tone::Warn);
    assert_eq!(badge(true, false).0, "On");
    assert_eq!(badge(false, true).0, "Off", "off in Settings is off, whatever the switch");
}

/*
 * With Wi-Fi off, nothing is asked of the driver: Enter's scan and C's join
 * are refused with the reason, and no request goes out, so the card is sent
 * nothing to transmit. The note on the Wi-Fi card says so.
 */
#[test]
fn with_wifi_off_no_scan_or_join_is_asked() {
    use nonos_app_skeleton::KEY_ENTER;
    use settings_screen_proofs::settings::schema::blocks::WIFI;
    use settings_screen_proofs::settings::state::wifi::refusal::RADIO_OFF;
    use settings_screen_proofs::settings::state::{store_value, FieldValue};
    let mut s = crate::power::general(1);
    s.section = settings_screen_proofs::settings::section::Section::Wifi;
    store_value(&mut s, nonos_policy_proto::Field::WifiRadio, FieldValue::Bool(false));
    s.wifi_networks[0] = ScanNetwork::new(b"Home", 90, true);
    s.wifi_network_count = 1;
    for code in [KEY_ENTER, u32::from(b'c'), u32::from(b'C')] {
        crate::power::key(&mut s, code);
        assert_eq!(s.wifi.pending.work(), None, "key {code}: nothing asked");
        assert!(!s.wifi_pass.active, "key {code}: no passphrase asked for");
        assert_eq!(s.wifi.notice, Some(RADIO_OFF), "key {code}");
    }
    assert!(WIFI[0].note.is_some_and(|n| n.contains("sends nothing")));
}
