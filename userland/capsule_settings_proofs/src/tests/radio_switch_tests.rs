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

//! With the computer's radio switch off, nothing on the Wi-Fi page asks the
//! radio for anything: Enter, a scan already queued, C and a join already
//! queued each stop and say why, and the list from before goes. The state
//! steps call the driver, so these hold their source.

const SCAN: &str = include_str!("../../../capsule_settings/src/settings/state/wifi/scan.rs");
const SCAN_NOW: &str =
    include_str!("../../../capsule_settings/src/settings/state/wifi/scan_now.rs");
const JOIN: &str = include_str!("../../../capsule_settings/src/settings/state/wifi/join.rs");
const STATUS: &str = include_str!("../../../capsule_settings/src/settings/state/wifi/status.rs");

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("{head}"));
    let rest = &src[at..];
    &rest[..rest.find("\n}\n").expect("its end")]
}

fn before(src: &str, first: &str, then: &str) -> bool {
    match (src.find(first), src.find(then)) {
        (Some(a), Some(b)) => a < b,
        _ => panic!("{first:?} or {then:?} missing"),
    }
}

#[test]
fn enter_reads_the_switch_and_refuses_before_queuing_a_scan() {
    let run = body(SCAN, "pub fn run_wifi_scan(");
    assert!(before(run, "refresh_wifi_status(state);", "scan_refusal("));
    assert!(run.contains("scan_refusal(radio_on(state), state.wifi_diag.radio_switch_off)"));
    assert!(before(run, "scan_refusal(", "Pending::ask(Work::Scan"));
    let refused = &run[run.find("scan_refusal(").unwrap()..];
    let refused = &refused[..refused.find("return;").unwrap()];
    assert!(refused.contains("clear_list(state);"));
    assert!(refused.contains("state.wifi.notice = Some(why);"));
}

#[test]
fn a_queued_scan_is_not_handed_to_the_driver_once_the_switch_is_off() {
    let now = body(SCAN_NOW, "pub fn scan_now(");
    assert!(now.contains("scan_refusal(true, state.wifi_diag.radio_switch_off)"));
    assert!(before(now, "refresh_wifi_status(state);", "state.wifi_diag.radio_switch_off"));
    assert!(before(now, "state.wifi_diag.radio_switch_off", "hand_off(state, Work::Scan"));
}

#[test]
fn a_join_is_refused_by_the_switch_when_asked_and_when_run() {
    let ask = body(JOIN, "pub fn connect_selected(");
    assert!(ask.contains("state.wifi_diag.radio_switch_off"));
    assert!(before(ask, "join_refusal(on, off, driver, on_row)", "Pending::ask(Work::Join"));
    let run = body(JOIN, "pub fn join_now(");
    assert!(run.contains("filter(|_| on && !off)"));
    assert!(before(run, "scan_refusal(on, off)", "hand_off(state, Work::Join"));
}

#[test]
fn the_list_goes_while_the_switch_reads_off() {
    let read = body(STATUS, "pub fn refresh_wifi_status(");
    let set = read.find("state.wifi_diag.radio_switch_off =").expect("read");
    let gone = read[set..].find("clear_list(state);").expect("then the list goes");
    assert!(read[set..set + gone].contains("if state.wifi_diag.radio_switch_off {"));
    let clear = body(SCAN, "pub(super) fn clear_list(");
    for f in ["wifi_network_count = 0", "wifi_cursor = 0", "wifi_scan = WifiScan::Idle"] {
        assert!(clear.contains(f), "{f}");
    }
}
