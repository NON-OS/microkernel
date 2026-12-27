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

//! The STARK proof line names the format the kernel's proof is in, so a
//! format 7 proof, which the gates still accept, is seen for what it is.

use crate::boots::*;
use crate::proofs::judge::facts::*;
use crate::proofs::judge::state::State;
use crate::proofs::judge::step::Item;

fn proof_line(format: Option<u8>) -> (State, String, String) {
    let s = line(&Facts { format, ..good() }, &signed(), Item::Proof);
    (s.state, s.result, s.reason)
}

#[test]
fn a_format_8_proof_is_named_on_its_line() {
    let (state, result, _) = proof_line(Some(8));
    assert_eq!(state, State::Proven);
    assert!(result.starts_with("format 8, "), "{result}");
}

#[test]
fn a_format_7_proof_is_named_with_its_provable_bits() {
    let (state, result, reason) = proof_line(Some(7));
    assert_eq!(state, State::Proven, "accepted by the gate, as it is");
    assert!(result.starts_with("format 7, "), "{result}");
    assert!(reason.contains("format 7") && reason.contains("78 provable bits"), "{reason}");
}

#[test]
fn a_format_the_window_could_not_read_names_none() {
    for format in [None, Some(9)] {
        let (_, result, reason) = proof_line(format);
        assert!(!result.contains("format"), "{result}");
        assert!(!reason.contains("format"), "{reason}");
    }
}

#[test]
fn the_format_never_makes_a_proof_the_loader_did_not_verify() {
    for format in [Some(7), Some(8)] {
        let f =
            Facts { format, record: Some(Record { proof: 0, attested: 0, ..RECORD }), ..good() };
        assert_ne!(line(&f, &signed(), Item::Proof).state, State::Proven);
    }
}
