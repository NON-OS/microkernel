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

use super::copy_rule::{admit_copy, CopyGrant, Parent, Refused};

fn measure(elf: &[u8]) -> [u8; 32] {
    *blake3::hash(elf).as_bytes()
}

const STD_TESTS: &[u8] = b"\x7fELF std_tests";
const SERVICE: &[u8] = b"\x7fELF a system service";

fn parent(registers_service: bool) -> Parent {
    Parent { measured: measure(STD_TESTS), holds: 0x1000_0000_0159, registers_service }
}

#[test]
fn a_program_re_running_itself_is_admitted_with_no_endpoint_unless_it_registers() {
    let admitted = Some((0x1000_0000_0059, 0x59));
    let copy = measure(STD_TESTS);
    assert_eq!(admit_copy(&parent(false), &copy, admitted), Ok(CopyGrant { caps: 0x1000_0000_0059, endpoint: false }));
    assert_eq!(admit_copy(&parent(true), &copy, admitted).map(|g| g.endpoint), Ok(true));
}

#[test]
fn a_parent_starting_another_programs_copy_is_refused() {
    let service = measure(SERVICE);
    assert_eq!(admit_copy(&parent(true), &service, Some((0x59, 0x59))), Err(Refused::NotSelf));
}

#[test]
fn an_unknown_program_or_a_missing_cap_is_refused() {
    let copy = measure(STD_TESTS);
    assert_eq!(admit_copy(&parent(false), &copy, None), Err(Refused::Unknown));
    let mut changed = STD_TESTS.to_vec();
    changed[5] ^= 1;
    assert_eq!(admit_copy(&parent(false), &measure(&changed), None), Err(Refused::Unknown), "a changed byte");
    let narrow = Parent { measured: copy, holds: 0x19, registers_service: false };
    assert_eq!(admit_copy(&narrow, &copy, Some((0x59, 0x59))), Err(Refused::MissingCap));
}
