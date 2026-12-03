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

//! A workbench record's changes, against what the formal model's `grant`,
//! `allowEndpoint`, `revoke`, `pause` and `resume` steps do to a workbench.

use super::rule::caps::{GRANTABLE, WORKBENCH};
use super::rule::record::{
    allow, allows, grant, pause, resume, revoke, Record, Refusal, MAX_ALLOWED,
};

#[test]
fn a_fresh_record_is_live_empty_and_at_generation_and_epoch_one() {
    let r = Record::fresh();
    assert!(!r.revoked && !r.paused);
    assert_eq!((r.generation, r.epoch, r.grants, r.allowed), (1, 1, 0, 0));
    assert!(!allows(&r, 4104));
}

#[test]
fn a_grant_carries_only_grantable_bits() {
    let r = Record::fresh();
    assert_eq!(grant(r, WORKBENCH, GRANTABLE), Err(Refusal::NotGrantable));
    assert_eq!(grant(r, 1 << 2, GRANTABLE), Err(Refusal::NotGrantable));
    assert_eq!(grant(r, 0, GRANTABLE).map(|r| r.grants), Ok(0));
    assert_eq!(grant(r, 1 << 2, 1 << 2).map(|r| r.grants), Ok(1 << 2));
}

#[test]
fn allowing_adds_once_refuses_port_zero_and_stops_when_full() {
    let mut r = Record::fresh();
    assert_eq!(allow(r, 0), Err(Refusal::NoPort));
    r = allow(r, 4104).unwrap();
    assert!(allows(&r, 4104));
    assert_eq!(allow(r, 4104), Ok(r), "allowing twice changes nothing");
    for p in 1..MAX_ALLOWED as u32 {
        r = allow(r, 5000 + p).unwrap();
    }
    assert_eq!(r.allowed, MAX_ALLOWED);
    assert_eq!(allow(r, 9999), Err(Refusal::Full));
    assert!(allows(&r, 4104) && allows(&r, 5000 + MAX_ALLOWED as u32 - 1));
    assert!(!allows(&r, 0) && !allows(&r, 9999));
}

#[test]
fn revoke_retires_everything_and_is_final() {
    let r = allow(grant(Record::fresh(), 1 << 2, 1 << 2).unwrap(), 4104).unwrap();
    let v = revoke(r);
    assert!(v.revoked && v.paused);
    assert_eq!((v.grants, v.allowed), (0, 0));
    assert!(!allows(&v, 4104));
    assert_eq!(v.epoch, r.epoch + 1, "every tag minted before stops verifying");
    assert_eq!(v.generation, r.generation + 1, "every message in flight is dropped");
    assert_eq!(resume(v), Err(Refusal::Revoked));
    assert_eq!(grant(v, 0, GRANTABLE), Err(Refusal::Revoked));
    assert_eq!(allow(v, 4104), Err(Refusal::Revoked));
    assert!(revoke(v).revoked, "revoking again keeps it revoked");
}

#[test]
fn pause_keeps_the_epoch_and_grants_and_resume_restores_running() {
    let r = allow(grant(Record::fresh(), 1 << 2, 1 << 2).unwrap(), 4104).unwrap();
    let p = pause(r);
    assert!(p.paused && !p.revoked);
    assert_eq!((p.epoch, p.grants), (r.epoch, r.grants), "a resumed workbench's tags still verify");
    assert!(allows(&p, 4104));
    assert_eq!(p.generation, r.generation + 1, "messages in flight at the pause are dropped");
    let q = resume(p).unwrap();
    assert!(!q.paused);
    assert_eq!((q.epoch, q.grants, q.generation), (p.epoch, p.grants, p.generation));
}

#[test]
fn the_counters_saturate_rather_than_wrap() {
    let mut r = Record::fresh();
    r.epoch = u64::MAX;
    r.generation = u64::MAX;
    let v = revoke(r);
    assert_eq!((v.epoch, v.generation), (u64::MAX, u64::MAX));
    assert!(v.revoked);
    assert_eq!(pause(r).generation, u64::MAX);
}
