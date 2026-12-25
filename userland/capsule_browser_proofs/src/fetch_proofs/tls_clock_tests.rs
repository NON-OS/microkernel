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

//! A clock that cannot judge a certificate stops the fetch before the
//! ClientHello: nothing is sent, the fetch is refused like a certificate
//! that did not check out, and the page says why in words.

use super::fetch_fixtures::{step, url_of};
use super::fetch_wire::FakeWire;
use crate::browser::fetch::retryable_error::retryable_error;
use crate::browser::fetch::tls::clock::{can_judge, FLOOR};
use crate::browser::fetch::tls_reason::reason;
use crate::browser::fetch::types::{Fetch, Phase, TlsWhy};

/// An https fetch whose socket has just been accepted, on a wire whose
/// wall clock reads `rtc`.
fn at_hello(rtc: u64) -> (FakeWire, Fetch) {
    let mut w = FakeWire::at(1_000);
    w.rtc = Some(rtc);
    let f = Fetch::new(url_of("https://example.com/"), 7, Phase::TlsHello, 1_000);
    (w, f)
}

#[test]
fn an_unset_clock_sends_nothing_and_says_so() {
    let (mut w, mut f) = at_hello(0);
    step(&mut w, &mut f);
    assert_eq!((f.phase, f.error), (Phase::Error, Some("tls handshake refused")));
    assert_eq!(f.tls_why, Some(TlsWhy::Clock(0)));
    assert!(w.sent_on(7).is_empty(), "no ClientHello");
    assert_eq!(reason(&f), "This computer's clock is not set, so the site's certificate cannot be checked. Set the date and time in Settings, then try again.");
}

#[test]
fn a_clock_before_this_browser_was_made_sends_nothing_and_says_so() {
    for rtc in [20000101000000, 20200615120000, FLOOR - 1] {
        let (mut w, mut f) = at_hello(rtc);
        step(&mut w, &mut f);
        assert_eq!(f.tls_why, Some(TlsWhy::Clock(rtc)), "{rtc}");
        assert!(w.sent_on(7).is_empty(), "{rtc}: no ClientHello");
        let said = reason(&f);
        assert!(said.starts_with("The clock is wrong (it reads "), "{said}");
        assert!(said.ends_with("so this site can't be checked."), "{said}");
    }
    let (mut w, mut f) = at_hello(20200615120000);
    step(&mut w, &mut f);
    assert!(reason(&f).contains("2020-06-15 12:00 UTC"));
}

#[test]
fn a_clock_from_the_floor_on_sends_the_hello_and_judges_by_it() {
    for rtc in [FLOOR, 20261224014300] {
        let (mut w, mut f) = at_hello(rtc);
        step(&mut w, &mut f);
        assert_eq!(f.tls_why, None, "{rtc}");
        assert!(!w.sent_on(7).is_empty(), "{rtc}: the ClientHello went out");
        assert_eq!(f.tls.as_ref().map(|t| t.now), Some(rtc), "judged at the same reading");
    }
}

/*
 * Reloading does not help until the clock is right, so the refusal is not
 * one the fetch retries on its own.
 */
#[test]
fn the_refusal_is_not_retried_and_the_floor_is_already_past() {
    assert!(!retryable_error("tls handshake refused"));
    assert!(can_judge(20260601000000), "the time the other fetch proofs run at");
    assert!(!can_judge(0));
    assert_eq!(FLOOR % 1_000_000, 0, "a whole day");
}
