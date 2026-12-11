// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Once the trust prompt is up, the release is read again on the recheck
//! ticks until it reads as vouched for, for two minutes at most.

use super::fixture::listing;
use crate::store::fill_order::{next, recheck, RECHECK_MS, TRUST_RECHECKS};
use crate::store::trust_ask::await_trust;

#[test]
fn asking_sets_a_recheck_a_few_seconds_on() {
    let mut l = listing(b"community.hello", b"Hello");
    (l.known.described, l.known.judged) = (true, true);
    await_trust(&mut l.known, false, 1_000);
    assert!(l.known.trusting);
    assert_eq!((l.known.recheck_at, l.known.rechecks), (Some(1_000 + RECHECK_MS), 0));
    let all = vec![l];
    assert_eq!(next(&all, Some(0), 1_000), None, "not at once");
    assert_eq!(next(&all, Some(0), 1_000 + RECHECK_MS), Some((0, true)));
}

#[test]
fn rechecks_go_on_until_vouched_or_the_cap() {
    let mut l = listing(b"community.hello", b"Hello");
    await_trust(&mut l.known, false, 0);
    for n in 1..=TRUST_RECHECKS {
        recheck(&mut l.known, 0);
        assert_eq!((l.known.recheck_at, l.known.rechecks), (Some(RECHECK_MS), n));
    }
    recheck(&mut l.known, 0);
    assert_eq!((l.known.recheck_at, l.known.trusting), (None, false), "past the cap: press r");
    assert!(TRUST_RECHECKS as u64 * RECHECK_MS <= 120_000);
    await_trust(&mut l.known, false, 0);
    l.known.vouched = true;
    recheck(&mut l.known, 0);
    assert_eq!((l.known.recheck_at, l.known.trusting), (None, false), "vouched: done");
}
