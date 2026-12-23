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
//! A registry row is fetched only once its view 40 row is proven to hold
//! the same release hash, live; a listing is asked again on its schedule.

use nonos_settle_proto::Fetch;

use super::fixture::{followed, listed, listing, prove, row, NOW, URI};
use crate::follow::{Ask, Plan, FOLLOW_EVERY, FOLLOW_RETRY, ROW_WAIT};
use crate::work::WorkCache;

fn asked_rows() -> (Plan, WorkCache, nonos_settle_proto::Listed) {
    let (entry, release) = listing();
    let f = followed(&entry);
    let (mut plan, mut work) = (Plan::default(), WorkCache::default());
    assert_eq!(plan.next(std::slice::from_ref(&f), &mut work, NOW), Some(Ask::Listing(f.clone())));
    let l = listed(&entry, &release);
    plan.on_listing(&f, Some(vec![l.clone()]), NOW);
    (plan, work, l)
}

#[test]
fn a_row_is_fetched_once_its_proof_holds_its_hash() {
    let (mut plan, mut work, l) = asked_rows();
    assert_eq!(plan.next(&[], &mut work, NOW), None, "not before the proof is read");
    prove(&mut work, &row(l.release_hash, false));
    let want = Fetch::Release { url: URI.to_vec(), release_hash: l.release_hash };
    assert_eq!(plan.next(&[], &mut work, NOW), Some(Ask::Fetch(want)));
    assert!(!plan.waits());
}

#[test]
fn a_forged_row_the_proof_does_not_hold_is_dropped() {
    let (mut plan, mut work, _) = asked_rows();
    assert_eq!(plan.next(&[], &mut work, NOW), None);
    prove(&mut work, &row([0xee; 32], false));
    assert_eq!(plan.next(&[], &mut work, NOW), None);
    assert!(!plan.waits(), "the row is gone");
}

#[test]
fn a_withdrawn_release_is_not_fetched() {
    let (mut plan, mut work, l) = asked_rows();
    assert_eq!(plan.next(&[], &mut work, NOW), None);
    prove(&mut work, &row(l.release_hash, true));
    assert_eq!(plan.next(&[], &mut work, NOW), None);
    assert!(!plan.waits());
}

#[test]
fn a_row_never_proven_is_dropped_after_row_wait() {
    let (mut plan, mut work, _) = asked_rows();
    assert_eq!(plan.next(&[], &mut work, NOW + ROW_WAIT - 1), None);
    assert!(plan.waits());
    assert_eq!(plan.next(&[], &mut work, NOW + ROW_WAIT), None);
    assert!(!plan.waits());
}

#[test]
fn a_release_the_listing_holds_is_not_asked_for() {
    let (mut entry, release) = listing();
    entry.releases.push(release.clone());
    let f = followed(&entry);
    let mut plan = Plan::default();
    plan.on_listing(&f, Some(vec![listed(&entry, &release)]), NOW);
    assert!(!plan.waits());
}

#[test]
fn a_listing_is_asked_again_after_follow_every_or_after_a_failure() {
    let (entry, _) = listing();
    let f = followed(&entry);
    let (mut plan, mut work) = (Plan::default(), WorkCache::default());
    let all = [f.clone()];
    assert!(plan.next(&all, &mut work, NOW).is_some());
    assert_eq!(plan.next(&all, &mut work, NOW + FOLLOW_RETRY - 1), None, "unanswered");
    assert!(plan.next(&all, &mut work, NOW + FOLLOW_RETRY).is_some(), "failed, asked again");
    plan.on_listing(&f, Some(vec![]), NOW + FOLLOW_RETRY);
    let answered = NOW + FOLLOW_RETRY;
    assert_eq!(plan.next(&all, &mut work, answered + FOLLOW_EVERY - 1), None);
    assert!(plan.next(&all, &mut work, answered + FOLLOW_EVERY).is_some());
}
