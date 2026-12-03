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

//! MkTpmOwner's SEAL on a real TPM 2.0 (NKA-2026-006): each refusal before
//! anything changes, the probe that stops SEAL while the TPM is still
//! unsealed, and after SEAL the kernel's keys unchanged while undefine,
//! the lockout clear and a password CreatePrimary fail.

use super::dir::Dir;
use super::floor_release::here;
use super::release::{approve, release};
use super::swtpm::Swtpm;
use super::tools::{hex, tool};
use crate::loader_floor::floor_seq::{floor_with, raise_with};
use crate::security::tpm::device_secret::approved_key;
use crate::security::tpm::machine_key::create::build_create;
use crate::security::tpm::machine_key::derive::derive;
use crate::security::tpm::machine_key::primary::{owner_policy, OwnerAuth};
use crate::security::tpm::owner::seal::seal_with;
use crate::security::tpm::owner::{seal, state, SealError, POLICY_SET};
use crate::security::tpm::transact;

fn submit(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    // SAFETY: the test's own swtpm, over TCP.
    unsafe { transact(cmd, out) }.ok()
}

/// The response code `cmd` draws.
fn rc(cmd: &[u8]) -> u32 {
    let mut out = [0u8; 1024];
    let n = submit(cmd, &mut out).expect("answered");
    assert!(n >= 10);
    u32::from_be_bytes([out[6], out[7], out[8], out[9]])
}

/// A command on `handle` with one password session presenting the empty
/// authValue, then `params`.
fn with_empty_password(cc: u32, handles: &[u32], params: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    for h in handles {
        body.extend_from_slice(&h.to_be_bytes());
    }
    body.extend_from_slice(&9u32.to_be_bytes());
    body.extend_from_slice(&0x4000_0009u32.to_be_bytes());
    body.extend_from_slice(&[0, 0, 0, 0, 0]);
    body.extend_from_slice(params);
    let mut cmd = vec![0x80, 0x02];
    cmd.extend_from_slice(&((10 + body.len()) as u32).to_be_bytes());
    cmd.extend_from_slice(&cc.to_be_bytes());
    cmd.extend_from_slice(&body);
    cmd
}

const OWNER: u32 = 0x4000_0001;
const LOCKOUT: u32 = 0x4000_000A;

fn undefine(index: u32) -> Vec<u8> {
    with_empty_password(0x0000_0122, &[OWNER, index], &[])
}

fn clear_by_lockout() -> Vec<u8> {
    with_empty_password(0x0000_0126, &[LOCKOUT], &[])
}

/// A TPM with the loader's pair in place, the floor at 1.
fn installed(name: &str) -> Option<Swtpm> {
    let t = Swtpm::start(name)?;
    assert!(raise_with(submit, &here(&t), 1));
    Some(t)
}

fn unsealed() -> bool {
    let s = state().expect("state");
    !s.owner_auth_set && !s.lockout_auth_set
}

#[test]
fn seal_refuses_without_the_pair_without_consent_and_when_already_set() {
    {
        let Some(_t) = Swtpm::start("seal_refuses_without_the_pair") else {
            return;
        };
        assert_eq!(seal(true), Err(SealError::PairNotOurs), "no pair on a new TPM");
        assert!(unsealed());
    }
    {
        let Some(_t) = installed("seal_refuses_without_consent") else {
            return;
        };
        assert_eq!(seal(false), Err(SealError::NoConsent), "the flag is required");
        assert!(unsealed(), "nothing changed");
    }
    let Some(t) = installed("seal_refuses_when_already_set") else {
        return;
    };
    tool(Some(&t), "tpm2_changeauth", &["-c", "l", &format!("hex:{}", hex(&[3u8; 32]))]);
    assert_eq!(seal(true), Err(SealError::AlreadySealed), "lockout already set");
    assert!(!state().expect("state").owner_auth_set, "and the owner is left as it was");
}

#[test]
fn a_probe_that_differs_stops_seal_before_any_auth_changes() {
    let Some(_t) = installed("a_probe_that_differs_stops_seal_before_any_auth_changes") else {
        return;
    };
    let differs = |how: OwnerAuth| Ok(if how == OwnerAuth::Policy { [1u8; 32] } else { [0u8; 32] });
    assert_eq!(seal_with(true, differs), Err(SealError::ProbeMismatch));
    assert!(unsealed(), "the TPM is still unsealed");
    /* A probe that fails is reported with the policy as the one step done. */
    let fails = |how: OwnerAuth| match how {
        OwnerAuth::Password => Ok([0u8; 32]),
        OwnerAuth::Policy => Err(crate::security::tpm::machine_key::KeyError::Refused(0x99D)),
    };
    assert!(matches!(seal_with(true, fails), Err(SealError::Failed { done: POLICY_SET, .. })));
    assert!(unsealed());
}

#[test]
fn after_seal_the_keys_are_the_same_and_the_pair_holds() {
    let Some(t) = installed("after_seal_the_keys_are_the_same_and_the_pair_holds") else {
        return;
    };
    let r = release(&[0x11; 32], &[0x22; 32]);
    tool(Some(&t), "tpm2_pcrextend", &[&format!("9:sha256={}", hex(&r.extend))]);
    let approval = approve(7, &r);
    let key_before = derive(b"blockfs.data.v1").expect("way 1 before");
    let kek_before = approved_key(&approval, b"blockfs.data.v2").expect("way 3 before");
    let password_primary = build_create(&[0u8; 32], 0x4000_0009);

    assert_eq!(seal(true), Ok(()));
    let s = state().expect("state");
    assert_eq!((s.owner_auth_set, s.lockout_auth_set, s.pair_ours), (true, true, true));

    assert_eq!(derive(b"blockfs.data.v1").ok(), Some(key_before), "way 1's key");
    assert_eq!(approved_key(&approval, b"blockfs.data.v2").ok(), Some(kek_before), "way 3's key");

    let codes = [
        ("NV_UndefineSpace 0x01000022", rc(&undefine(0x0100_0022))),
        ("NV_UndefineSpace 0x01000023", rc(&undefine(0x0100_0023))),
        ("Clear by lockout", rc(&clear_by_lockout())),
        ("CreatePrimary by password", rc(&password_primary)),
    ];
    eprintln!("after SEAL: {codes:x?}");
    /* TPM_RC_BAD_AUTH on the owner, TPM_RC_AUTH_FAIL on the DA-protected
     * lockout, each for session 1. */
    assert_eq!(codes.map(|(_, c)| c), [0x9A2, 0x9A2, 0x98E, 0x9A2]);
    assert_eq!(floor_with(submit, &here(&t)), Some(1), "the floor holds");
    assert!(raise_with(submit, &here(&t), 2), "and the release policy still raises it");
    assert_eq!(seal(true), Err(SealError::AlreadySealed), "one-shot");
}

/// The state a seal leaves when it stops after the owner's authValue and
/// before the lockout's: the owner policy set and the owner sealed, the
/// lockout still on the empty password.
fn stopped_before_lockout(t: &Swtpm) {
    let dir = Dir::new();
    std::fs::write(dir.file("owner.policy"), owner_policy()).expect("write policy");
    tool(Some(t), "tpm2_setprimarypolicy", &["-C", "o", "-L", &dir.file("owner.policy"), "-g", "sha256"]);
    tool(Some(t), "tpm2_changeauth", &["-c", "o", &format!("hex:{}", hex(&[5u8; 32]))]);
    let s = state().expect("state");
    assert_eq!((s.owner_auth_set, s.lockout_auth_set), (true, false), "the stopped seal's state");
}

#[test]
fn a_seal_stopped_before_the_lockout_is_finished_by_the_next() {
    let Some(t) = installed("a_seal_stopped_before_the_lockout_is_finished_by_the_next") else {
        return;
    };
    stopped_before_lockout(&t);
    assert_eq!(seal(false), Err(SealError::NoConsent), "consent still required");
    assert!(!state().expect("state").lockout_auth_set);
    assert_eq!(seal(true), Ok(()));
    let s = state().expect("state");
    assert_eq!((s.owner_auth_set, s.lockout_auth_set, s.pair_ours), (true, true, true));
    assert_eq!(rc(&clear_by_lockout()), 0x98E, "the lockout is sealed");
    assert_eq!(seal(true), Err(SealError::AlreadySealed), "and nothing is left to finish");
}

#[test]
fn an_owner_someone_else_set_is_not_finished() {
    let Some(t) = installed("an_owner_someone_else_set_is_not_finished") else {
        return;
    };
    tool(Some(&t), "tpm2_changeauth", &["-c", "o", &format!("hex:{}", hex(&[6u8; 32]))]);
    assert_eq!(seal(true), Err(SealError::AlreadySealed), "a password owner with no policy of ours");
    assert!(!state().expect("state").lockout_auth_set, "its lockout left as it was");
}
