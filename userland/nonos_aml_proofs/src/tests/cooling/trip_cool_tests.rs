// NONOS Operating System (AGPL-3.0-or-later)
//! A cooling trip's answer, believed or refused at the edges: -50 °C and
//! 150 °C are believed, a tenth of a kelvin past either is refused, 0 K and
//! the widest integer are refused, and no answer is not a refusal. The
//! defaults start the fan before the processors slow, both under the bound.

use crate::thermal::UNREAD_TRIPS;
use crate::thermal::{cool_refused, milli_celsius, ACTIVE_DEFAULT_MC, COOL_HOTTEST_MC};
use crate::thermal::{ABSURD_CRT, ABSURD_HOT, PASSIVE_DEFAULT_MC, REFUSED_AC, REFUSED_PSV};

#[test]
fn the_edges_of_a_cooling_trip() {
    for (raw, refused) in [
        (2232, false),
        (2231, true),
        (4231, false),
        (4232, true),
        (0, true),
        (u64::MAX, true),
        (3232, false),
    ] {
        assert_eq!(cool_refused(Some(raw)), refused, "{raw} tenths of a kelvin");
    }
    assert!(!cool_refused(None), "no integer is unread, not refused");
    assert_eq!(milli_celsius(4231), Some(149_950));
    assert!(milli_celsius(4232).is_some_and(|mc| mc > COOL_HOTTEST_MC));
}

#[test]
fn the_defaults_cool_sooner_than_the_bound_and_are_read_again() {
    const { assert!(ACTIVE_DEFAULT_MC < PASSIVE_DEFAULT_MC && PASSIVE_DEFAULT_MC < COOL_HOTTEST_MC) };
    assert_eq!(UNREAD_TRIPS & (REFUSED_PSV | REFUSED_AC), REFUSED_PSV | REFUSED_AC);
}

/// An absurd _CRT or _HOT is told and nothing more: its bits are not ones
/// that read the trips again.
#[test]
fn an_absurd_crt_or_hot_is_only_told() {
    assert_eq!(UNREAD_TRIPS & (ABSURD_CRT | ABSURD_HOT), 0);
}
