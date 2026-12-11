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

//! What MkTpmOwner STATE reports on a real TPM 2.0 (NKA-2026-006): the
//! owner and lockout authorisations as TPMA_PERMANENT gives them, and the
//! floor pair checked against the definition of the loader on the answer of the TPM.

use super::floor_release::{here, policy};
use crate::security::tpm::owner::pair_names::{definition, is_ours, BASE, COUNTER};
use super::swtpm::Swtpm;
use super::tools::{hex, tool};
use crate::loader_floor::floor_seq::raise_with;
use crate::loader_floor::pair::{base_public, counter_public};
use crate::loader_floor::policy_cmd::{nv_read_public, parse_nv_public};
use crate::loader_floor::policy_digest::auth_policy;
use crate::security::tpm::owner::state;
use crate::security::tpm::transact;

fn submit(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    // SAFETY: the swtpm of the test, over TCP.
    unsafe { transact(cmd, out) }.ok()
}

fn set_auth(t: &Swtpm, hierarchy: &str) {
    let mut secret = [0u8; 32];
    std::io::Read::read_exact(&mut std::fs::File::open("/dev/urandom").expect("urandom"), &mut secret)
        .expect("random");
    tool(Some(t), "tpm2_changeauth", &["-c", hierarchy, &format!("hex:{}", hex(&secret))]);
}

#[test]
fn a_new_tpm_has_no_owner_and_no_pair() {
    let Some(_t) = Swtpm::start("a_new_tpm_has_no_owner_and_no_pair") else {
        return;
    };
    let s = state().expect("state");
    assert_eq!((s.owner_auth_set, s.lockout_auth_set, s.pair_ours), (false, false, false));
    assert_eq!(s.word(), 0);
}

/// The kernel definition of the pair, under a release key, is the one the
/// loader defines under it: the name check of the kernel passes the TPM
/// answer for the pair of the loader, and the two definitions are equal bytes.
#[test]
fn the_loaders_pair_passes_the_kernels_name_check() {
    let Some(t) = Swtpm::start("the_loaders_pair_passes_the_kernels_name_check") else {
        return;
    };
    let p = here(&t);
    assert!(raise_with(submit, &p, 1));
    let key_name = p.key_name();
    let loader_auth = auth_policy(&key_name);
    for (index, loader) in [(COUNTER, counter_public(&loader_auth)), (BASE, base_public(&loader_auth))] {
        let kernel = definition(index, &key_name).expect("a pair index");
        assert_eq!(kernel, loader, "{index:#x}: one definition");
        let found = read_public(&t, index);
        assert!(is_ours(&found.0, &found.1, &kernel), "{index:#x}: the TPM's answer passes");
        let other = definition(index, &policy(9, &[]).key_name()).expect("a pair index");
        assert!(!is_ours(&found.0, &found.1, &other), "{index:#x}: not under another key");
    }
}

/// The public area and name the TPM answers for `index`, through the loader
/// own command and parser.
fn read_public(_t: &Swtpm, index: u32) -> (Vec<u8>, Vec<u8>) {
    let mut out = [0u8; 512];
    let n = submit(&nv_read_public(index), &mut out).expect("answered");
    let (public, name) = parse_nv_public(&out, n).expect("parsed");
    (public.to_vec(), name.to_vec())
}

#[test]
fn the_owner_and_lockout_bits_follow_the_tpm() {
    let Some(t) = Swtpm::start("the_owner_and_lockout_bits_follow_the_tpm") else {
        return;
    };
    set_auth(&t, "o");
    let s = state().expect("state");
    assert_eq!((s.owner_auth_set, s.lockout_auth_set), (true, false));
    set_auth(&t, "l");
    assert_eq!(state().expect("state").word() & 0b11, 0b11);
}

#[test]
fn a_squatted_pair_fails_the_name_check() {
    let Some(t) = Swtpm::start("a_squatted_pair_fails_the_name_check") else {
        return;
    };
    for index in ["0x01000022", "0x01000023"] {
        tool(Some(&t), "tpm2_nvdefine", &[index, "-C", "o", "-s", "8", "-a", "authread|authwrite|no_da"]);
    }
    assert!(!state().expect("state").pair_ours);
}
