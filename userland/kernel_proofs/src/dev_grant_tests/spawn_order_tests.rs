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

//! Where a console grant joins the request of a capsule in the spawn path
//! (local_child.rs, read as text): after the tag is proved, before the one
//! admission, so the sum is held to the ceiling with the rest.

const SPAWN: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs"
);

#[test]
fn a_grant_is_added_after_the_tag_is_proved_and_held_to_the_ceiling_with_the_rest() {
    let at = |needle: &str| SPAWN.find(needle).unwrap_or_else(|| panic!("{needle}"));
    let proof = at("proved(elf, trailer, requested_caps)?");
    let grants = at("requested_caps | crate::security::dev_grants::granted(&measurement)");
    let admit = at("rules::local_admit(true, asked, held)");
    assert!(proof < grants && grants < admit);
    assert_eq!(SPAWN.matches("local_admit(").count(), 1, "one admission, of the sum");
}
