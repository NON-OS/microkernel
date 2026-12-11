// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A Platform Key too large for the probe buffer is present, not missing
//! (NKA-2026-048).

#[path = "../../src/security/check/pk_rule.rs"]
mod pk_rule;

use pk_rule::{present, PkRead};

#[test]
fn a_pk_larger_than_the_buffer_is_present() {
    assert!(present(PkRead::TooLarge));
}

#[test]
fn a_pk_read_whole_is_present_unless_all_zero() {
    assert!(present(PkRead::Read(&[0, 0, 1])));
    assert!(present(PkRead::Read(&[0x30; 2048])));
    assert!(!present(PkRead::Read(&[0; 2048])));
    assert!(!present(PkRead::Read(&[])));
    assert!(!present(PkRead::Missing));
}

#[test]
fn the_check_reads_buffer_too_small_as_present_and_the_flag_says_present() {
    let src = include_str!("../../src/security/check/secure_boot.rs");
    let pk = &src[src.find("pub fn check_platform_key").unwrap_or(0)..];
    let too_small = "Err(e) if e.status() == Status::BUFFER_TOO_SMALL => present(PkRead::TooLarge)";
    assert!(pk.contains(too_small));
    let ctx = include_str!("../../src/security/types/context.rs");
    assert!(ctx.contains("platform_key_present") && !ctx.contains("platform_key_verified"));
}
