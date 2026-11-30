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

//! What a dictionary-attack lockout does to the kernel's TPM keys
//! (NKA-2026-006, for MkTpmOwner's SEAL). The derived primaries' template
//! (machine_key/consts.rs OBJECT_ATTRIBUTES, 0x00040032) and the AK's
//! (ak/attributes.rs, 0x00050072) leave noDA clear, so both are
//! DA-protected. Any local process can drive the TPM into lockout by failing
//! the password of an index or object it made itself. Before SEAL the empty
//! lockout authorisation resets that at once; after SEAL nobody holds it,
//! and only time does. These tests measure which keys a lockout stops.

use super::swtpm::Swtpm;
use super::tools::{attempt, tool};
use crate::security::tpm::enroll::ak_sign;
use crate::security::tpm::machine_key::derive::derive;

/// Fail the password of a DA-protected index of our own until the TPM locks
/// out; the failures it took.
fn lock_out(t: &Swtpm) -> u32 {
    tool(Some(t), "tpm2_nvdefine", &["0x01500001", "-C", "o", "-s", "8", "-a", "authread|authwrite", "-p", "right"]);
    for n in 1..=32 {
        attempt(t, "tpm2_nvread", &["0x01500001", "-C", "0x01500001", "-P", "wrong", "-s", "8"]);
        let text = String::from_utf8_lossy(&tool(Some(t), "tpm2_getcap", &["properties-variable"])).into_owned();
        if text.lines().any(|l| l.trim() == "inLockout:                 1") {
            return n;
        }
    }
    panic!("the TPM never locked out");
}

fn property(t: &Swtpm, name: &str) -> String {
    let text = String::from_utf8_lossy(&tool(Some(t), "tpm2_getcap", &["properties-variable"])).into_owned();
    text.lines().find(|l| l.starts_with(name)).unwrap_or_else(|| panic!("{name} listed")).to_string()
}

#[test]
fn a_lockout_and_the_kernels_keys() {
    let Some(t) = Swtpm::start("a_lockout_and_the_kernels_keys") else {
        return;
    };
    let before = derive(b"da/probe").expect("a derivation before the lockout");
    assert!(ak_sign(&[7u8; 32]).is_ok(), "the AK signs before the lockout");
    let tries = lock_out(&t);
    eprintln!(
        "swtpm: locked out after {tries} failures; {}; {}; {}",
        property(&t, "TPM2_PT_MAX_AUTH_FAIL"),
        property(&t, "TPM2_PT_LOCKOUT_INTERVAL"),
        property(&t, "TPM2_PT_LOCKOUT_RECOVERY")
    );
    /* The derivation authorises its primary by PolicyPCR alone: no
     * authValue is checked, so a lockout leaves it working. */
    assert_eq!(derive(b"da/probe").ok(), Some(before), "the derivation in lockout");
    /* The AK is used with its empty authValue, which a lockout refuses. */
    let signed = ak_sign(&[7u8; 32]);
    eprintln!("AK sign in lockout: {signed:?}");
    assert!(signed.is_err(), "the AK in lockout");
    /* Before SEAL the empty lockout authorisation ends it. */
    tool(Some(&t), "tpm2_dictionarylockout", &["-c"]);
    assert!(ak_sign(&[7u8; 32]).is_ok(), "the AK after the reset");
}
