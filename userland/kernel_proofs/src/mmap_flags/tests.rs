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


use super::consts::{flags_refused, MAP_GUARDED, PROT_EXEC, PROT_READ, PROT_WRITE};

const AT: u64 = 0x8000_0000;

#[test]
fn what_std_go_and_the_c_library_ask_for_is_allowed() {
    for flags in [PROT_READ, PROT_READ | PROT_WRITE, PROT_READ | PROT_EXEC, PROT_READ | PROT_WRITE | MAP_GUARDED, 0] {
        assert!(!flags_refused(0, flags), "{flags:#x} with the kernel's choice");
    }
    assert!(!flags_refused(AT, PROT_READ | PROT_WRITE), "a fixed read-write mapping");
}

#[test]
fn write_and_execute_together_are_refused() {
    assert!(flags_refused(0, PROT_WRITE | PROT_EXEC));
    assert!(flags_refused(0, PROT_READ | PROT_WRITE | PROT_EXEC));
    assert!(flags_refused(AT, PROT_READ | PROT_WRITE | PROT_EXEC));
    assert!(flags_refused(0, PROT_READ | PROT_WRITE | PROT_EXEC | MAP_GUARDED));
}

#[test]
fn guards_are_only_for_an_address_the_kernel_picks() {
    assert!(!flags_refused(0, PROT_READ | PROT_WRITE | MAP_GUARDED));
    assert!(flags_refused(AT, PROT_READ | PROT_WRITE | MAP_GUARDED));
}

#[test]
fn an_unknown_bit_is_refused_not_ignored() {
    for bit in (0..32).map(|b| 1u32 << b) {
        let known = [PROT_READ, PROT_WRITE, PROT_EXEC, MAP_GUARDED].contains(&bit);
        assert_eq!(flags_refused(0, PROT_READ | bit), !known, "bit {bit:#x}");
    }
    // The Linux flags the C library passes in the next argument would be
    // refused here, so they must never move into this one.
    assert!(flags_refused(0, 0x22));
}
