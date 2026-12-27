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

use super::*;
use crate::export::{check_export, decode, encode, Export, Refused};
use crate::BootError;

fn file() -> Export {
    Export { statement: loader(), trailer: TRAILER.to_vec(), facts: "keys: development\n".into() }
}

#[test]
fn a_true_file_reads_back_and_holds() {
    let e = file();
    let back = decode(&encode(&e)).unwrap();
    assert_eq!(back, e);
    assert_eq!(check_export(&back), Ok(()));
}

#[test]
fn a_changed_proof_byte_is_refused_by_the_gate() {
    let mut bytes = encode(&file());
    let at = bytes.len() - 4 - file().facts.len() - 100;
    bytes[at] ^= 1;
    let e = decode(&bytes).unwrap();
    assert!(matches!(check_export(&e), Err(Refused::Gate(BootError::Proof(_)))));
}

#[test]
fn words_that_are_not_the_statement_of_the_fields_are_refused() {
    for i in 0..9 {
        let mut e = file();
        e.statement.words[i] ^= 1;
        assert_eq!(check_export(&decode(&encode(&e)).unwrap()), Err(Refused::Words), "word {i}");
    }
    let mut e = file();
    e.statement.measurement[5] ^= 1;
    assert_eq!(check_export(&e), Err(Refused::Words));
    let mut e = file();
    e.statement.epoch += 1;
    assert_eq!(check_export(&e), Err(Refused::Words));
}

#[test]
fn a_file_of_another_shape_is_refused_before_any_check() {
    let good = encode(&file());
    let mut cases = vec![good[..good.len() - 1].to_vec(), [&good[..], &[0]].concat()];
    let mut magic = good.clone();
    magic[0] = b'X';
    let mut tail = good.clone();
    tail[6] = b'2';
    let mut slot = good.clone();
    slot[8] = 1;
    let mut facts = good.clone();
    let last = facts.len() - 1;
    facts[last] = 0xFF;
    cases.extend([magic, tail, slot, facts, Vec::new()]);
    for c in cases {
        assert_eq!(decode(&c), Err(Refused::Shape));
    }
}
