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
//! The app name, held to the kernel strip rule and read once: the keyring
//! A machine with no TPM has no machine root, so the keyring holds no
//! developer key there. It answers ENODEV for that alone, and the Terminal
//! says the machine has no TPM instead of that the image has no key.

use devkey_proofs::derive::no_tpm;

#[test]
fn a_root_missing_for_want_of_a_tpm_is_told_apart() {
    assert!(no_tpm(-19));
}

#[test]
fn every_other_failure_of_the_root_stays_unnamed() {
    for e in [-5, -13, -22, -110] {
        assert!(!no_tpm(e), "{e}");
    }
}
