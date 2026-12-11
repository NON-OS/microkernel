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

//! What decides a TPM challenge before any credential is sent: the name of
//! the attestation key, and evidence that does not hold.

use super::juror::{evidence, DRAWN, EK_PUBLIC, HELD, LOCAL_CA, SECRET};
use nsh_ek::{ak_name, Check, EkRefusal, Evidence, NotGenuine, Root, Vote, ROOTS};

#[test]
fn the_ak_name_is_the_independent_value() {
    // Python hashlib.sha256 over the kernel AK template (the 20 bytes of
    // tools/nsh-enrol/src/ak.rs) with x = 01 x 32 and y = 02 x 32.
    let want = "000be259c1f4701f1a5825cba56e4f0d2e3b7430fcb96e0ee0d8ccdd5ae86be35e2c";
    let got: String = ak_name(&[1; 32], &[2; 32]).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(got, want);
    assert_ne!(ak_name(&[1; 32], &[2; 32]), ak_name(&[2; 32], &[1; 32]));
}

#[test]
fn evidence_that_does_not_hold_is_a_vote_before_any_credential() {
    let name = ak_name(&[1; 32], &[2; 32]);
    let vote = |e: &Evidence<'_>, roots: &[Root]| {
        Check::open(e, roots, &SECRET, &[7; 64], DRAWN).expect_err("refused")
    };
    let chain = Vote::NotGenuine(NotGenuine::Certificate(EkRefusal::Chain));
    assert_eq!(vote(&evidence(&name), &ROOTS), chain, "no pinned vendor root signed it");
    let other = Evidence { registered: false, ..evidence(&name) };
    assert_eq!(vote(&other, &HELD), Vote::NotGenuine(NotGenuine::NotTheKey));
    let cut = Evidence { ek_area: &EK_PUBLIC[..40], ..evidence(&name) };
    assert_eq!(vote(&cut, &HELD), Vote::NotGenuine(NotGenuine::Certificate(EkRefusal::Key)));
    let wrong = Evidence { ek_cert: LOCAL_CA, ..evidence(&name) };
    assert!(matches!(vote(&wrong, &HELD), Vote::NotGenuine(NotGenuine::Certificate(_))));
}
