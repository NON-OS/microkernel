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

//! What a registrar reads from a machine, on any bytes: an EK public area is
//! taken only as one of the two template shapes, at their exact lengths; a
//! credential made to a key read has a blob and a secret; and no certificate
//! and intermediate lead a key no vendor made to a pinned vendor root.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nsh_ek::{check_ek, make_credential, EkPublic, ROOTS};

/// TPM2B_PUBLIC lengths of the EK profile templates L-1 and L-2.
const RSA_AREA: usize = 2 + 56 + 2 + 256;
const ECC_AREA: usize = 2 + 54 + 2 + 32 + 2 + 32;

fuzz_target!(|data: &[u8]| {
    let ek = EkPublic::parse(data);
    match &ek {
        Some(EkPublic::Rsa(_)) => assert_eq!(data.len(), RSA_AREA),
        Some(EkPublic::Ecc(..)) => assert_eq!(data.len(), ECC_AREA),
        None => {}
    }
    if let Some(ek) = &ek {
        if let Some(c) = make_credential(ek, &[0x0b; 34], &[0x5a; 32], &[0x77; 64]) {
            assert!(!c.blob.is_empty() && !c.secret.is_empty());
        }
    }
    let Some((&cut, rest)) = data.split_first() else { return };
    let (cert, mid) = rest.split_at(usize::from(cut).min(rest.len()));
    for key in [EkPublic::Rsa([0xc3; 256]), EkPublic::Ecc([1; 32], [2; 32])] {
        assert!(check_ek(cert, &[mid], &key, &ROOTS[..]).is_err());
    }
});
