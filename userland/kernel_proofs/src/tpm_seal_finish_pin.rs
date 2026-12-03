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

//! SEAL's FinishLockout arm, bound to the code. Verification proves the
//! plan (security/tpm/owner/seal_plan.rs) only chooses it with the owner set
//! and the lockout clear; this pin holds what the arm then sends: one probe
//! through the owner policy, then exactly one state-changing command, the
//! lockout's ChangeAuth. Nothing in it touches the owner.

const SEAL: &str = include_str!("../../../src/security/tpm/owner/seal.rs");

fn body<'a>(src: &'a str, name: &str) -> &'a str {
    let at = src.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("fn {name}"));
    let rest = &src[at..];
    &rest[..rest.find("\n}").unwrap_or_else(|| panic!("end of {name}"))]
}

#[test]
fn finishing_the_lockout_sends_one_lockout_change_and_nothing_else() {
    let b = body(SEAL, "finish_lockout");
    let probe = b.find("probe(OwnerAuth::Policy)").expect("the probe through the owner policy");
    let seal = b.find("seal_one(TPM_RH_LOCKOUT)").expect("the lockout sealed");
    assert!(probe < seal, "probed before anything changes");
    assert_eq!(b.matches("seal_one(").count(), 1, "one ChangeAuth");
    assert!(!b.contains("TPM_RH_OWNER"), "the owner is not touched");
    assert!(!b.contains("send("), "no other command");
}

#[test]
fn the_finish_arm_is_reached_only_through_the_plan() {
    let b = body(SEAL, "seal_with");
    let planned = b.find("Plan::FinishLockout => return finish_lockout(&probe),").expect("the arm");
    assert!(b[..planned].contains("match plan("), "decided by the plan first");
    assert_eq!(SEAL.matches("finish_lockout(").count(), 2, "defined once and called once");
}
