// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Once the trust prompt is up, the release is read again on the recheck
//! ticks until it reads as vouched for, for two minutes at most.
//! `t` asks the shell to stop trusting the developer key of a listing
//! vouched for, with OP_ASK_UNTRUST_KEY and the body the trust prompt takes;
//! the release is read again until it no longer reads as vouched for, and
//! each line says what happened in plain words.

use nonos_market_proto::Release;

use super::fixture::listing;
use crate::store::fill_order::{recheck, RECHECK_MS, TRUST_RECHECKS};
use crate::store::trust_ask::{await_trust, revokes, wants, OP_ASK_UNTRUST_KEY};
use crate::store::trust_said::{said, said_untrust, Trust, E_BUSY, E_PERM, NO_TRUSTED_KEY};

#[test]
fn only_a_community_listing_vouched_for_offers_it() {
    let mut l = listing(b"community.hello", b"Hello");
    assert!(!revokes(&l), "no release read");
    l.known.release = wants_release();
    assert!(!revokes(&l) && wants(&l), "not vouched: Enter trusts it");
    l.known.vouched = true;
    assert!(revokes(&l) && !wants(&l));
    let mut other = listing(b"linux.htop", b"htop");
    (other.known.release, other.known.vouched) = (wants_release(), true);
    assert!(!revokes(&other), "only an app built on this machine");
    assert_eq!(OP_ASK_UNTRUST_KEY, 0x0019);
}

fn wants_release() -> Option<Release> {
    Some(Release {
        version: b"x@1".to_vec(),
        note: vec![],
        package: [0; 32],
        proof_anchors: vec![],
    })
}

#[test]
fn rechecks_go_on_until_no_longer_vouched_or_the_cap() {
    let mut l = listing(b"community.hello", b"Hello");
    l.known.vouched = true;
    await_trust(&mut l.known, true, 1_000);
    assert!(l.known.untrusting && !l.known.trusting);
    assert_eq!(l.known.recheck_at, Some(1_000 + RECHECK_MS));
    for n in 1..=TRUST_RECHECKS {
        recheck(&mut l.known, 0);
        assert_eq!((l.known.recheck_at, l.known.rechecks), (Some(RECHECK_MS), n));
    }
    recheck(&mut l.known, 0);
    assert_eq!((l.known.recheck_at, l.known.untrusting), (None, false), "past the cap");
    await_trust(&mut l.known, true, 0);
    l.known.vouched = false;
    recheck(&mut l.known, 0);
    assert_eq!((l.known.recheck_at, l.known.untrusting), (None, false), "taken back: done");
}

#[test]
fn the_lines_say_what_happened() {
    assert_eq!(
        said_untrust(Trust::Said(0)),
        b"the system asks you to stop trusting its developer key"
    );
    assert_eq!(
        said_untrust(Trust::Said(E_BUSY)),
        b"another prompt is open: answer it, then press t"
    );
    assert_eq!(said_untrust(Trust::Said(E_PERM)), said(Trust::Said(E_PERM)));
    assert_eq!(said_untrust(Trust::Silent), said(Trust::Silent));
    assert_eq!(NO_TRUSTED_KEY, b"no developer key of this listing is trusted here");
}
