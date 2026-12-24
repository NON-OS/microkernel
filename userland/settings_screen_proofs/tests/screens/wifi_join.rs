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
//! person can act on: a wrong passphrase says to check it, a network out of
//! range says it was not heard. The passphrase typed for it is wiped the
//! moment the join is handed off, so no line after it can show it.

use nonos_wifi_client::ConnectResult;
use settings_screen_proofs::settings::schema::rows::Tone;
use settings_screen_proofs::settings::state::state_new;
use settings_screen_proofs::settings::state::wifi::join::join_now;
use settings_screen_proofs::settings::state::wifi::kinds::WifiConnect;
use settings_screen_proofs::settings::state::State;
use settings_screen_proofs::settings::ui::live_wifi::join;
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

fn line(s: &State) -> (String, Tone) {
    let mut b = ValBuf::new();
    let tone = join(&mut b, s);
    (b.as_str().to_string(), tone)
}

#[test]
fn a_wrong_passphrase_says_to_check_it() {
    // The handshake ran (frames went both ways), and the access point dropped it.
    let s = after_join(ConnectResult { code: -6, sent: 4, eapol: 2, ..Default::default() });
    let (said, tone) = line(&s);
    assert_eq!(said, "The handshake did not finish; check the passphrase");
    assert!(tone == Tone::Warn);
    let s = after_join(ConnectResult { code: -10, sent: 4, akm: 8, ..Default::default() });
    assert_eq!(line(&s).0, "WPA3: the access point did not accept the password");
}

#[test]
fn a_network_out_of_range_says_it_was_not_heard() {
    let s = after_join(ConnectResult { code: -2, ..Default::default() });
    assert_eq!(line(&s).0, "The network was not heard on any channel");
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
