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

//! A DSDT or SSDT cut short, declared zero bytes long, holding only its
//! header or declared past any real table gives no AML, and the boot says
//! which; every length between is read whole.

use crate::arch::x86_64::acpi::aml::block_len::{aml_len, why, Refused, HEADER, MAX_AML_LEN};

#[test]
fn a_length_under_the_header_is_short_and_reads_nothing() {
    for declared in [0u32, 1, 8, 35] {
        assert_eq!(aml_len(declared), Err(Refused::Short), "declared {declared}");
    }
}

#[test]
fn a_bare_header_has_no_aml() {
    assert_eq!(aml_len(HEADER as u32), Err(Refused::Empty));
}

#[test]
fn a_length_past_two_mib_is_refused_and_two_mib_is_read() {
    assert_eq!(aml_len(MAX_AML_LEN as u32 + 1), Err(Refused::TooLong));
    assert_eq!(aml_len(u32::MAX), Err(Refused::TooLong));
    assert_eq!(aml_len(MAX_AML_LEN as u32), Ok(MAX_AML_LEN - HEADER));
}

#[test]
fn every_length_between_reads_what_follows_the_header() {
    for declared in [37u32, 100, 4096, 65_536] {
        assert_eq!(aml_len(declared), Ok(declared as usize - HEADER));
    }
}

#[test]
fn each_refusal_has_its_own_plain_words() {
    let all = [Refused::Short, Refused::Empty, Refused::TooLong].map(why);
    assert!(all.iter().all(|w| !w.is_empty()));
    assert!(all[0] != all[1] && all[1] != all[2] && all[0] != all[2]);
    assert!(why(Refused::TooLong).contains("2 MiB"));
}
