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

//! The check code of a nox1 address, held to one worked out by Python's
//! base64 and hashlib, and refused for whatever is not a whole address.

use nonos_hd::sha256;

use crate::shield::pool_code::code;

#[test]
fn the_code_is_the_one_worked_out_outside() {
    let text = format!("nox1{}a", "q7".repeat(1_002));
    assert_eq!(code(&text, sha256).as_deref(), Some("dvta cukd r7wi 2kqx zslf"));
}

#[test]
fn one_letter_changed_anywhere_changes_the_code() {
    let text = format!("nox1{}a", "q7".repeat(1_002));
    let own = code(&text, sha256);
    /* The last six letters hold the checksum alone, which the shield
     * checks before anything is paid. */
    for at in (4..1_998).step_by(97) {
        let mut other = text.clone().into_bytes();
        other[at] = if other[at] == b'c' { b'd' } else { b'c' };
        let other = code(std::str::from_utf8(&other).unwrap(), sha256);
        assert!(other.is_some() && other != own, "letter {at}");
    }
}

#[test]
fn what_is_not_a_whole_address_has_no_code() {
    let text = format!("nox1{}a", "q7".repeat(1_002));
    let last_bit = format!("{}b", &text[..2_008]);
    for not_one in ["", "nox1", &text[..2_008], &text[1..], &last_bit, &text.to_uppercase()] {
        assert_eq!(code(not_one, sha256), None);
    }
    assert_eq!(code(&text.replacen('7', "1", 1), sha256), None);
}
