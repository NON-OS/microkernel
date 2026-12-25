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

//! The key a passphrase is stretched into (passphrase_key.rs) starts as
//! zeros, and Argon2id writes it only once the derivation has run: every
//! refusal comes before the output is touched. Each refused parameter and
//! each refused output length is tried with an output filled with a
//! pattern, which reads the same after the refusal, and the stretch of a
//! passphrase under refused parameters answers the refusal.

use super::super::error::VolumeError;
use super::super::key_header::Sealed;
use super::super::passphrase_key::stretch;
use crate::crypto::util::argon2::{argon2id, Argon2Error, Params, MAX_M_KIB, MAX_P, MAX_T};

const FILL: u8 = 0xA5;

/// Parameters outside the RFC's range or the kernel's bounds, each one off.
const REFUSED: &[Params] = &[
    Params { m_kib: 64, t: 1, p: 0 },
    Params { m_kib: 64, t: 1, p: MAX_P + 1 },
    Params { m_kib: 64, t: 0, p: 1 },
    Params { m_kib: 64, t: MAX_T + 1, p: 1 },
    Params { m_kib: 7, t: 1, p: 1 },
    Params { m_kib: 8 * 4 - 1, t: 1, p: 4 },
    Params { m_kib: MAX_M_KIB + 1, t: 1, p: 1 },
];

const ANSWERED: Params = Params { m_kib: 64, t: 1, p: 1 };

fn untouched(out: &[u8], what: &str) {
    assert!(out.iter().all(|&b| b == FILL), "{what}: the output was written: {out:02x?}");
}

#[test]
fn argon2id_writes_no_output_it_refuses() {
    let mut between = || {};
    for &params in REFUSED {
        let mut out = [FILL; 32];
        assert_eq!(
            argon2id(b"pass", &[1; 32], params, &mut out, &mut between),
            Err(Argon2Error::BadParams)
        );
        untouched(&out, &format!("{params:?}"));
    }
    for len in [0, 1, 3] {
        let mut out = vec![FILL; len];
        assert_eq!(
            argon2id(b"pass", &[1; 32], ANSWERED, &mut out, &mut between),
            Err(Argon2Error::BadParams)
        );
        untouched(&out, &format!("an output of {len} bytes"));
    }
    let mut out = [FILL; 32];
    assert_eq!(argon2id(b"pass", &[1; 32], ANSWERED, &mut out, &mut between), Ok(()));
    assert!(out.iter().any(|&b| b != FILL), "the parameters it answers are written");
}

#[test]
fn a_stretch_under_refused_parameters_answers_the_refusal() {
    for &params in REFUSED {
        let sealed = Sealed { params, salt: [1; 32], nonce: [2; 12], key_and_tag: [3; 48] };
        assert_eq!(
            stretch(b"pass", &sealed),
            Err(VolumeError::Stretch(Argon2Error::BadParams)),
            "{params:?}"
        );
    }
}
