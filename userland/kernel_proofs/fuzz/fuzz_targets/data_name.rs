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

//! Any bytes as the name an MkData call gives, through the kernel's own
//! name checks, mounted by path as the kernel builds them: a well-formed
//! name is one flat name under the root, never a dot name and never a
//! directory, and a kept name is reached only by a caller with ForeignExec.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/syscall/microkernel/data/kept_name.rs"]
mod kept_name;
#[path = "../../../../src/syscall/microkernel/data/name_shape.rs"]
mod name_shape;

fuzz_target!(|data: &[u8]| {
    let Some((&foreign, name)) = data.split_first() else { return };
    if name_shape::well_formed(name) {
        assert!(name.len() >= 2 && name.len() <= 64 && name[0] == b'/' && name[1] != b'.');
        assert!(!name[1..].contains(&b'/') && name.is_ascii());
    }
    assert_eq!(name_shape::is_user_root(name), name == b"/u");
    let foreign = foreign & 1 != 0;
    let mut asked = false;
    let reached = kept_name::may_reach(name, || {
        asked = true;
        foreign
    });
    let kept = kept_name::KEPT.iter().any(|k| name.starts_with(k));
    assert_eq!(kept_name::is_kept(name), kept);
    assert_eq!(asked, kept, "ForeignExec is asked about exactly the kept names");
    assert_eq!(reached, !kept || foreign);
});
