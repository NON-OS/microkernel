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

//! The Network page by keyboard alone and by ear. Down and Up stop on every
//! control of the page, each in view at every text size; each row is said
//! in words, its label then its state, and the control under the cursor with
//! the keys that change it; a change that is refused says why. Its goldens
//! hold the page at the largest text, at its top and at its end.

use nonos_app_skeleton::{
    KEY_DOWN, KEY_END, KEY_ENTER, KEY_HOME, KEY_LEFT, KEY_PAGE_DOWN, KEY_RIGHT, KEY_UP,
};
use nonos_policy_proto::apps::routes::{with_route, NYM as APP_NYM, TOR as APP_TOR};
use nonos_policy_proto::apps::{BROWSER, OPTIONAL, STORE, WALLET};
use nonos_policy_proto::Field;
use nonos_toolkit::font::ttf::text_scale;
use settings_screen_proofs::settings::schema::{field_count, Slot};
use settings_screen_proofs::settings::section::Section;
use settings_screen_proofs::settings::state::status::StatusKind;
use settings_screen_proofs::settings::state::{
    current_slot, store_value, view_h, FieldValue, State,
};
use settings_screen_proofs::settings::ui::app_route_row::{route_said, route_words, SHORT};
use settings_screen_proofs::settings::ui::scroll::cursor_rect;
use settings_screen_proofs::settings::ui::spoken::{
    connection_line, focused_line, page_lines, status_line, UNREAD,
};
use settings_screen_proofs::wifi::{Lease, NetStatus};

use crate::golden::check;
use crate::power::{general, key, shot};

const NYM: u8 = nonos_policy_proto::route::NYM;

const HOME: Lease = Lease { ip: [10, 3, 0, 7], prefix: 24, gw: [10, 3, 0, 1], dns: [10, 3, 0, 1] };

fn network(step: u8) -> State {
    let mut s = general(step);
    s.section = Section::Network;
    s
}

fn known(step: u8) -> State {
    let mut s = network(step);
    store_value(&mut s, Field::NetworkRoute, FieldValue::U8(NYM));
    store_value(&mut s, Field::AppRoutes, FieldValue::U64(0));
    s.wifi_diag.net = NetStatus::Bound { lease: HOME, port: 1 };
    s
}

/// Every control of the page, in the order Down reaches them.
fn controls() -> Vec<String> {
    let mut v = vec![String::from("route"), String::from("apps")];
    v.extend((0..OPTIONAL.len()).map(|i| format!("app {i}")));
    v
}

/// The control under the cursor, by name.
fn at(s: &State) -> String {
    match current_slot(s) {
        Some(Slot::Field(Field::NetworkRoute)) => String::from("route"),
        Some(Slot::Field(Field::AppRoutes)) => String::from("apps"),
        Some(Slot::AppRoute(i)) => format!("app {i}"),
        _ => String::from("something else"),
    }
}

fn under_cursor_shown(s: &State) -> bool {
    let Some((y, h)) = cursor_rect(s) else { return false };
    let top = s.scroll_px[Section::Network.index()];
    y >= top && y + h <= top + view_h(s)
}

/// Down from the top stops on each control once, in page order, then comes
/// round; Up goes back the same way; each control is in view when reached.
/// Called from the one test that changes the text size.
pub fn every_control_is_reached_in_view_at_every_text_size() {
    let want = controls();
    assert_eq!(field_count(Section::Network), want.len());
    for step in 0..text_scale::step_count() {
        let mut s = known(step);
        key(&mut s, KEY_HOME);
        let mut seen = vec![at(&s)];
        assert!(under_cursor_shown(&s), "text step {step}: the first control is off the pane");
        for _ in 1..want.len() {
            key(&mut s, KEY_DOWN);
            seen.push(at(&s));
            assert!(under_cursor_shown(&s), "text step {step}: {:?} is off the pane", seen.last());
        }
        assert_eq!(seen, want, "text step {step}");
        for back in want.iter().rev().skip(1) {
            key(&mut s, KEY_UP);
            assert_eq!(&at(&s), back, "text step {step}");
            assert!(under_cursor_shown(&s), "text step {step}: {back:?} is off the pane");
        }
        key(&mut s, KEY_END);
        assert_eq!(Some(&at(&s)), want.last());
        assert!(under_cursor_shown(&s), "text step {step}: End hides the last control");
    }
}

fn plain(line: &str) {
    assert!(!line.is_empty() && line.len() <= 190, "{} bytes: {line}", line.len());
    let low = line.to_lowercase();
    for jargon in ["dhcp", "lease", "ipc", "net.core", "u64", "u8", "bool", "some(", "(none"] {
        assert!(!low.contains(jargon), "{jargon} in {line}");
    }
}

#[test]
fn each_row_is_said_by_its_label_then_its_state_in_words() {
    let s = known(1);
    let lines = page_lines(&s);
    lines.iter().for_each(|l| plain(l));
    let starts: Vec<&str> = lines.iter().map(|l| l.split(':').next().unwrap()).collect();
    for label in ["Default network", "Nym cover", "Clock", "Connection", "IP address", "Gateway"] {
        assert!(starts.contains(&label), "{label} not said: {lines:?}");
    }
    for app in OPTIONAL {
        let name = core::str::from_utf8(app.name).unwrap();
        assert!(lines.iter().any(|l| l.starts_with(&format!("{name}: "))), "{name}");
    }
    assert!(lines.iter().any(|l| l == "Default network: Nym mixnet"), "{lines:?}");
    assert!(lines.iter().any(|l| l == "Connection: Connected"), "{lines:?}");
    assert!(lines.iter().any(|l| l == "IP address: 10.3.0.7"), "{lines:?}");
}

#[test]
fn a_state_not_read_is_said_so_and_a_warning_says_why() {
    let s = network(1);
    let lines = page_lines(&s);
    lines.iter().for_each(|l| plain(l));
    assert!(lines.contains(&format!("Default network: {UNREAD}")), "{lines:?}");
    let name = core::str::from_utf8(OPTIONAL[0].name).unwrap();
    assert!(lines.contains(&format!("{name}: {UNREAD}")), "{lines:?}");
    // The page's warnings carry the line under their label.
    let clock = lines.iter().find(|l| l.starts_with("Clock: ")).unwrap();
    assert!(clock.contains(". "), "the clock says why: {clock}");
}

#[test]
fn the_connection_is_said_as_it_is() {
    let mut s = known(1);
    assert_eq!(connection_line(&s), "Connection: Connected");
    s.wifi_diag.no_internet = true;
    assert!(connection_line(&s).starts_with("Connection: Connected, but no internet"));
    s.wifi_diag.no_internet = false;
    s.wifi_diag.net = NetStatus::Unbound { port: 1 };
    let waiting = connection_line(&s);
    assert_ne!(waiting, "Connection: Connected");
    plain(&waiting);
}

#[test]
fn the_control_under_the_cursor_says_its_keys_and_its_place() {
    let mut s = known(1);
    key(&mut s, KEY_HOME);
    let n = controls().len();
    assert_eq!(
        focused_line(&s).unwrap(),
        format!("Default network: Nym mixnet. Left and Right choose. 1 of {n}")
    );
    key(&mut s, KEY_DOWN);
    let all = focused_line(&s).unwrap();
    assert!(
        all.contains("Enter puts every app on the default") && all.ends_with(&format!("2 of {n}"))
    );
    for (i, app) in OPTIONAL.iter().enumerate() {
        key(&mut s, KEY_DOWN);
        let line = focused_line(&s).unwrap();
        plain(&line);
        let name = core::str::from_utf8(app.name).unwrap();
        assert!(
            line.starts_with(&format!("{name}: Uses the system's choice: Nym mixnet. ")),
            "{line}"
        );
        assert!(line.ends_with(&format!("{} of {n}", i + 3)), "{line}");
    }
}

/* Each app says the network it leaves through: its own, or the default of
 * the system by name, as the network it will take. */
#[test]
fn each_app_says_the_network_it_leaves_through() {
    let mut s = known(1);
    let own = with_route(with_route(0, BROWSER, APP_TOR), WALLET, APP_NYM);
    store_value(&mut s, Field::AppRoutes, FieldValue::U64(own));
    let said = |s: &State, bit| route_words(s, bit).unwrap();
    assert_eq!((said(&s, BROWSER), said(&s, WALLET)), ("Tor".into(), "Nym mixnet".into()));
    assert_eq!(said(&s, STORE), "Default: Nym");
    let spoken = |s: &State, bit| route_said(s, bit).unwrap();
    assert_eq!(spoken(&s, STORE), "Uses the system's choice: Nym mixnet");
    assert_eq!((spoken(&s, BROWSER), spoken(&s, WALLET)), ("Tor".into(), "Nym mixnet".into()));
    store_value(&mut s, Field::NetworkRoute, FieldValue::U8(nonos_policy_proto::route::TOR));
    assert_eq!(said(&s, STORE), "Default: Tor", "the default as it is now");
    assert_eq!(said(&s, BROWSER), "Tor", "its own stays its own");
    store_value(&mut s, Field::NetworkRoute, FieldValue::Unknown);
    assert_eq!(said(&s, STORE), "System default", "a default not read is not named");
    assert_eq!(spoken(&s, STORE), "System default");
    store_value(&mut s, Field::AppRoutes, FieldValue::Unknown);
    assert_eq!(route_words(&s, STORE), None);
    for (short, long) in SHORT.iter().zip(nonos_policy_proto::route::ROUTE_LABELS) {
        assert!(long.starts_with(short.as_bytes()), "{short} in the order of the stored byte");
        assert!(format!("Default: {short}").len() <= "System default".len() + 1);
    }
}

/*
 * A refused change said nothing a person could hear: the reason was only on
 * the status strip. It is now said, with the reason.
 */
#[test]
fn a_refused_change_says_why_and_nothing_else_is_said_unasked() {
    let mut s = network(1);
    assert_eq!(status_line(&s), None);
    key(&mut s, KEY_HOME);
    key(&mut s, KEY_DOWN);
    key(&mut s, KEY_ENTER);
    let said = status_line(&s).unwrap();
    assert!(s.status.kind == StatusKind::Error);
    assert!(said.starts_with("Refused: ") && said.contains("not read"), "{said}");
    plain(&said);
    for k in [KEY_LEFT, KEY_RIGHT] {
        key(&mut s, KEY_DOWN);
        key(&mut s, k);
        let said = status_line(&s).unwrap();
        assert!(said.starts_with("Refused: ") && said.contains("nothing changed"), "{said}");
    }
    // The default network, when the store does not answer, says what was not
    // done and why, once.
    let mut s = known(1);
    key(&mut s, KEY_HOME);
    key(&mut s, KEY_RIGHT);
    let said = status_line(&s).unwrap();
    assert!(said.starts_with("Not saved: ") && said.contains("did not answer"), "{said}");
    assert!(!said.contains("Refused: Not"), "{said}");
}

fn source(rel: &str) -> String {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_settings/src").join(rel);
    std::fs::read_to_string(&path).expect(rel)
}

// Said on the held log as the page opens, after each key on it, and when
// the link changes while it is open.
#[test]
fn the_page_is_said_where_it_is_shown() {
    let opens = source("settings/state/set_section.rs");
    assert!(opens.contains("spoken::say_all(&crate::settings::ui::spoken::page_lines(state))"));
    let keys = source("settings/event/on_event_browsing.rs");
    assert!(keys.contains("if state.section == Section::Network && moves_or_changes(code)"));
    let tick = source("settings/page_tick.rs");
    assert!(tick.contains("if now != was"));
    let spoken = source("settings/ui/spoken.rs");
    assert!(spoken.contains("Line::new(b\"SETTINGS\").text(b\"Network: \")"));
}

/// The goldens at the largest text: the page's top with the cursor on the
/// default network, and its end, the last control under the cursor and the
/// rows under it brought up by Page Down. Called from the one test that
/// changes the text size.
pub fn matches_its_goldens_at_the_largest_text() {
    let mut s = known(text_scale::step_count() - 1);
    key(&mut s, KEY_HOME);
    check("settings_network_largest_top", &shot(&s));
    key(&mut s, KEY_END);
    key(&mut s, KEY_PAGE_DOWN);
    check("settings_network_largest_end", &shot(&s));
}
