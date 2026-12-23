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

//! What the panel formats at paint time: a heading never cut inside a
//! character, numbers as digits, and the longest line fits its row.

use crate::text::valbuf::{ValBuf, CAP};

#[test]
fn a_query_written_into_a_full_heading_never_cuts_a_character() {
    let mut v = ValBuf::new();
    v.push_str(&"a".repeat(CAP - 1));
    v.push_str("é");
    assert_eq!(v.as_str(), "a".repeat(CAP - 1), "the two byte e does not fit in one");
    let mut v = ValBuf::new();
    v.push_str("No setting matches \"Größe\".");
    assert_eq!(v.as_str(), "No setting matches \"Größe\".");
}

/* The Wi-Fi rows format numbers and ids at paint time without allocating. */
#[test]
fn decimal_and_hex_go_in_as_digits() {
    let mut b = ValBuf::new();
    b.push_dec(0);
    b.push_str(" ");
    b.push_dec(4_294_967_295);
    b.push_str(" ");
    b.push_hex16(0x10EC);
    b.push_str(":");
    b.push_hex16(0xC821);
    assert_eq!(b.as_str(), "0 4294967295 10ec:c821");
}

#[test]
fn the_longest_no_driver_line_fits_the_row() {
    let mut b = ValBuf::new();
    b.push_str("Wi-Fi chip ");
    b.push_hex16(0x14C3);
    b.push_str(":");
    b.push_hex16(0x0616);
    b.push_str(" has no NØNOS driver; use Ethernet or USB tethering");
    assert!(b.as_str().ends_with("USB tethering"), "{}", b.as_str());
    assert!(b.as_str().len() <= CAP);
}

#[test]
fn opening_the_wifi_page_with_no_driver_says_its_line_on_serial() {
    let src = include_str!("../../../capsule_settings/src/settings/state/wifi/enter.rs");
    let enter = src.find("pub fn enter_wifi(").expect("enter_wifi");
    let refresh = src[enter..].find("refresh_wifi(state);").expect("adapters first");
    let say = src[enter..].find("say_no_driver(state);").expect("then the line");
    assert!(refresh < say);
    let body = &src[src.find("fn say_no_driver(").expect("say_no_driver")..];
    assert!(
        body.find("if state.wifi.driver.is_some()").expect("only with no driver")
            < body.find("no_driver(&mut b, state);").expect("the page's own words")
    );
    assert!(body.contains("Line::new(b\"SETTINGS\").text(b\"Wi-Fi: \")"));
}

#[test]
fn a_radio_switch_with_wifi_off_is_said_before_any_link() {
    let link = include_str!("../../../capsule_settings/src/settings/ui/live_link.rs");
    assert!(
        link.contains(r#"pub const RADIO_SWITCH_OFF: &str = "The radio switch has Wi-Fi off";"#)
    );
    let at = link.find("pub fn link(").expect("link");
    let driver = link[at..].find("let Some(driver) = state.wifi.driver else").expect("a driver");
    let switch = link[at..].find("if state.wifi_diag.radio_switch_off {").expect("the switch");
    let joined = link[at..].find("state.wifi.joined()").expect("then the link");
    assert!(driver < switch && switch < joined);
    let status = include_str!("../../../capsule_settings/src/settings/state/wifi/status.rs");
    assert!(status
        .contains("radio_switch_off = driver.and_then(|d| d.radio_switch_off()) == Some(true)"));
}

#[test]
fn a_failed_join_says_the_pages_line_on_serial_without_the_network_name() {
    let src = include_str!("../../../capsule_settings/src/settings/state/wifi/apply.rs");
    let joined = src.find("Answer::Joined {").expect("the join's answer");
    let set = src[joined..].find("state.wifi_connect =").expect("its outcome set");
    let say = src[joined..].find("say_failed(state);").expect("then said");
    assert!(set < say);
    let body = &src[src.find("fn say_failed(").expect("say_failed")..];
    assert!(body.contains("if let WifiConnect::Failed(r) = state.wifi_connect"));
    assert!(body.contains("failed_line(&r)"), "the page's own words");
    assert!(body.contains("Line::new(b\"SETTINGS\").text(b\"Wi-Fi: not joined: \")"));
    assert!(!body.contains("ssid"), "the network's name stays off serial");
    let page = include_str!("../../../capsule_settings/src/settings/ui/live_wifi.rs");
    assert!(page.contains("b.push_str(failed_line(&r));"), "the page shows the same line");
}
