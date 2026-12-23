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

//! The reason byte MkBootFacts reports: each refusal maps to its class, and
//! the byte follows the last attempt.

use super::error::AttestDocError as E;
use super::reason::*;
use crate::security::tpm::error::TpmError;
use crate::security::tpm::machine_key::KeyError;
use crate::security::tpm::quote::QuoteError;

const ATTEST: &str = include_str!("../../../../../src/security/attest_doc/attest.rs");

#[test]
fn each_refusal_maps_to_its_class() {
    let table = [
        (E::Tpm(TpmError::NotPresent), 1),
        (E::RegistryIncomplete, 2),
        (E::Tpm(TpmError::Timeout), 3),
        (E::Tpm(TpmError::InvalidResponse), 3),
        (E::Key(KeyError::BadLabel), 4),
        (E::Key(KeyError::Tpm(TpmError::NotPresent)), 4),
        (E::Quote(QuoteError::Truncated), 5),
        (E::PcrRead, 6),
        (E::PcrsMoved, 6),
        (E::LogTooLarge, 7),
        (E::MeasureFailed, 8),
    ];
    for (e, want) in table {
        assert_eq!(code(e), want, "{e:?}");
        assert_ne!(code(e), REASON_NONE, "a refusal never reads as none");
    }
}

#[test]
fn the_byte_follows_the_last_attempt() {
    assert_eq!(last(), REASON_NOT_TRIED, "nothing attempted");
    assert_eq!(REASON_NOT_TRIED, 9);
    note::<()>(&Err(E::LogTooLarge));
    assert_eq!(last(), REASON_LOG);
    note::<()>(&Err(E::Tpm(TpmError::NotPresent)));
    assert_eq!(last(), REASON_NO_TPM);
    note(&Ok(()));
    assert_eq!(last(), REASON_NONE, "a document made clears it");
}

#[test]
fn every_attempt_is_noted() {
    let text: String = ATTEST.chars().filter(|c| !c.is_whitespace()).collect();
    let body = &text[text.find("pubfnattest(").expect("attest")..];
    assert!(body.starts_with(
        "pubfnattest(challenge:&[u8;32])->Result<AttestationDoc,AttestDocError>{\
         letoutcome=load_ak().map_err(AttestDocError::Tpm).and_then(|h|produce(h,challenge));\
         super::reason::note(&outcome);outcome}"
    ));
}
