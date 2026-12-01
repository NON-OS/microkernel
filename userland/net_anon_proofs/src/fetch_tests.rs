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
//! When the next consensus is fetched (fetch_rule.rs, Tor's client rule), and
//! that a refetch which brings the same consensus does not start again.

use crate::fetch_rule::{newer, next_fetch, window, FLOOR_SECONDS, NOT_NEWER_SECONDS};

/// The hourly network: valid-after T, fresh-until T+1h, valid-until T+3h.
const T: u64 = 1_795_000_000;
const FU: u64 = T + 3600;
const VU: u64 = T + 10_800;

#[test]
fn the_window_is_tors_for_an_hourly_consensus() {
    /* Tor: start fresh-until + 3/4 of the hour; span 7/8 of what is left. */
    assert_eq!(window(T, FU, VU), (T + 6300, 3937));
}

#[test]
fn every_fetch_falls_in_the_window_and_never_while_the_consensus_is_fresh() {
    for random in [0, 1, 3936, 3937, 7_777_777, u64::MAX] {
        let at = next_fetch(T, FU, VU, random, T);
        assert!((T + 6300..T + 6300 + 3937).contains(&at), "{random}: {at}");
        assert!(at > FU && at < VU);
    }
}

#[test]
fn a_clock_already_past_the_window_still_waits_a_minute() {
    /* The loop seen in a boot: a consensus no longer fresh by the clock was
     * fetched again at once, and again. The schedule never says "now". */
    assert_eq!(next_fetch(T, FU, VU, 5, VU + 99), VU + 99 + FLOOR_SECONDS);
    assert_eq!(next_fetch(T, FU, VU, 5, FU), T + 6305);
}

#[test]
fn only_a_newer_consensus_replaces_the_one_in_hand() {
    assert!(newer(T, T + 3600));
    assert!(!newer(T, T), "the same one, served again");
    assert!(!newer(T, T - 3600), "an older one");
}

#[test]
fn a_refresh_refuses_a_consensus_no_newer_before_it_touches_the_entries() {
    let path =
        concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_net_anon/src/manager/dir_install.rs");
    let src = std::fs::read_to_string(path).unwrap();
    let check = src.find("if state.refreshing && !newer(state.valid_after, doc.valid_after) {");
    assert!(
        check.expect("checked") < src.find("state.entries = doc.entries;").expect("the install")
    );
    assert!(src.contains("state.retry_after = now.saturating_add(NOT_NEWER_SECONDS);"));
    assert_eq!(NOT_NEWER_SECONDS, 300);
}
