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

//! The module table hands the rollback record to its rule at any length.

const MODULES: &str = include_str!("../../../../src/syscall/microkernel/install_source_modules.rs");

#[test]
fn a_rollback_module_of_any_length_reaches_the_rule() {
    let text: String = MODULES.chars().filter(|c| !c.is_whitespace()).collect();
    let body = &text[text.find("fnwell_formed(").expect("well_formed")..];
    let body = &body[..body.find("_=>true,").expect("its end")];
    assert!(!body.contains("MODULE_KIND_ROLLBACK"), "the rule refuses a wrong length, said");
}
