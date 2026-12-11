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

//! The network of each optional app, two bits an app: read and written by
//! the switch bit of the app, only the three routes taken, nothing past the
//! eight apps' slots.

use nonos_policy_proto::apps::routes::{
    route_for_service, route_of, valid, with_route, ALL_DEFAULT, DEFAULT, NYM, TOR,
};
use nonos_policy_proto::apps::{BROWSER, LINUX, MEDIA, OPTIONAL, WALLET};

#[test]
fn every_app_starts_on_the_default_and_each_slot_is_its_own() {
    for app in OPTIONAL {
        assert_eq!(route_of(ALL_DEFAULT, app.bit), DEFAULT, "{:?}", app.name);
    }
    let r = with_route(with_route(ALL_DEFAULT, BROWSER, TOR), WALLET, NYM);
    assert_eq!((route_of(r, BROWSER), route_of(r, WALLET), route_of(r, LINUX)), (TOR, NYM, DEFAULT));
    assert_eq!(route_of(with_route(r, BROWSER, DEFAULT), BROWSER), DEFAULT);
    assert_eq!(route_of(with_route(r, BROWSER, DEFAULT), WALLET), NYM, "the others stay");
}

#[test]
fn only_one_app_and_only_the_three_routes_are_written() {
    assert_eq!(with_route(ALL_DEFAULT, BROWSER | WALLET, TOR), ALL_DEFAULT, "two apps at once");
    assert_eq!(with_route(ALL_DEFAULT, 0, TOR), ALL_DEFAULT, "no app");
    assert_eq!(with_route(ALL_DEFAULT, BROWSER, 3), ALL_DEFAULT, "no fourth route");
    assert_eq!(route_of(u64::MAX, BROWSER | WALLET), DEFAULT);
}

#[test]
fn a_stored_value_is_valid_only_with_three_routes_in_sixteen_bits() {
    let mut r = ALL_DEFAULT;
    for app in OPTIONAL {
        r = with_route(r, app.bit, TOR);
        assert!(valid(r));
    }
    assert!(!valid(1 << 16), "past the eight apps");
    for i in 0..8 {
        assert!(!valid(3 << (2 * i)), "slot {i} holding 3");
    }
}

#[test]
fn a_service_takes_its_app_route_and_one_no_switch_covers_the_default() {
    let r = with_route(with_route(ALL_DEFAULT, BROWSER, TOR), MEDIA, NYM);
    assert_eq!(route_for_service(r, b"app.browser"), TOR);
    assert_eq!(route_for_service(r, b"app.video_player"), NYM, "every media app shares one switch");
    assert_eq!(route_for_service(r, b"app.terminal"), DEFAULT);
    assert_eq!(route_for_service(r, b""), DEFAULT);
}
