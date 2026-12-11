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

//! A sealed-tests vault key opens for the juror it was wrapped to, on the
//! bounty and panel it was wrapped for, and for nobody and nothing else.

#[path = "common/k.rs"]
mod k;
#[path = "common/x.rs"]
mod x;

use k::{kec, K};
use nonos_nox_chunks::{
    open_vault_key, wrap_vault_key, WrapWrong, VAULT_WRAP_TAG, WRAP_LEN, X25519,
};
use nonos_seal::{seal, NONCE_LEN};
use x::D;

const EPH: [u8; 32] = [7; 32];
const JUROR: [u8; 32] = [9; 32];
const OTHER: [u8; 32] = [11; 32];
const BOUNTY: [u8; 32] = [1; 32];
const PANEL: [u8; 32] = [2; 32];
const VAULT_KEY: [u8; 32] = [0x5a; 32];

fn wrapped() -> [u8; WRAP_LEN] {
    wrap_vault_key((&K, &D), &EPH, &D.public(&JUROR), (&BOUNTY, &PANEL), &VAULT_KEY).unwrap()
}

#[test]
fn a_wrap_is_eighty_bytes_and_opens_for_its_juror() {
    let w = wrapped();
    assert_eq!(WRAP_LEN, 80, "NoxProofBounty.WRAP_LEN");
    assert_eq!(w[..32], D.public(&EPH));
    assert_eq!(open_vault_key((&K, &D), &JUROR, (&BOUNTY, &PANEL), &w), Ok(VAULT_KEY));
}

#[test]
fn nobody_else_and_no_other_panel_opens_it() {
    let w = wrapped();
    let open = |sk: &[u8; 32], b: &[u8; 32], p: &[u8; 32], bytes: &[u8]| {
        open_vault_key((&K, &D), sk, (b, p), bytes)
    };
    assert_eq!(open(&OTHER, &BOUNTY, &PANEL, &w), Err(WrapWrong::Seal), "another juror");
    assert_eq!(open(&JUROR, &BOUNTY, &[3; 32], &w), Err(WrapWrong::Seal), "the appeal panel");
    assert_eq!(open(&JUROR, &[4; 32], &PANEL, &w), Err(WrapWrong::Seal), "another bounty");
    for i in 0..WRAP_LEN {
        let mut bent = w;
        bent[i] ^= 1;
        assert!(open(&JUROR, &BOUNTY, &PANEL, &bent).is_err(), "byte {i}");
    }
    assert_eq!(open(&JUROR, &BOUNTY, &PANEL, &w[..79]), Err(WrapWrong::Length));
    assert_eq!(
        open(&JUROR, &BOUNTY, &PANEL, &[w.as_slice(), &[0]].concat()),
        Err(WrapWrong::Length)
    );
}

#[test]
fn a_low_order_ephemeral_key_is_refused() {
    let mut w = wrapped();
    w[..32].copy_from_slice(&[0; 32]);
    assert_eq!(open_vault_key((&K, &D), &JUROR, (&BOUNTY, &PANEL), &w), Err(WrapWrong::LowOrder));
    assert_eq!(wrap_vault_key((&K, &D), &EPH, &[0; 32], (&BOUNTY, &PANEL), &VAULT_KEY), None);
}

/// The wrap is exactly what the spec says, rebuilt here from its parts.
#[test]
fn a_wrap_is_the_specs_derivation() {
    let (eph_pk, juror_pk) = (D.public(&EPH), D.public(&JUROR));
    let key = kec(&[VAULT_WRAP_TAG, &D.dh(&EPH, &juror_pk), &eph_pk, &juror_pk]);
    let mut body = [0u8; 48];
    seal(&key, &[0; NONCE_LEN], &[BOUNTY, PANEL].concat(), &VAULT_KEY, &mut body).unwrap();
    assert_eq!(wrapped().to_vec(), [&eph_pk[..], &body].concat());
}
