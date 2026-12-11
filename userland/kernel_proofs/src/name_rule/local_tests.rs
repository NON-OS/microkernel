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

//! `local.` names programs this machine built (security::local_build) and
//! `copy.` admitted copies (capsule_spawn::admitted_copies); no loaded
//! capsule takes either, or a name under one.

use super::rule::NameRefusal;
use super::tests::admit;

const STORE: &str = "com.example.game_2048";

#[test]
fn no_capsule_takes_a_local_builds_label() {
    // A signed capsule under `local.` would read, in a listing, as one of
    // them, and one of them as it.
    for ns in [STORE, "local", "systems.nonos.local"] {
        for publisher in [true, false] {
            assert_eq!(admit("local", false, ns, publisher), Err(NameRefusal::Reserved));
            let label = admit("local.0123456789abcdef.1", false, ns, publisher);
            assert_eq!(label, Err(NameRefusal::Reserved));
            let reply = admit("endpoint.local.0123456789abcdef.1.reply", true, ns, publisher);
            assert_eq!(reply, Err(NameRefusal::Reserved));
        }
    }
    let inner = admit("com.example.local", false, "com.example.local", true);
    assert_eq!(inner, Ok(()), "a component, not a substring");
    assert_eq!(admit("localhost", false, "localhost", true), Ok(()), "a component boundary");
}

#[test]
fn no_capsule_takes_an_admitted_copys_label() {
    for ns in [STORE, "copy", "systems.nonos.copy"] {
        for publisher in [true, false] {
            assert_eq!(admit("copy", false, ns, publisher), Err(NameRefusal::Reserved));
            let label = admit("copy.0123456789abcdef.1", false, ns, publisher);
            assert_eq!(label, Err(NameRefusal::Reserved));
            let reply = admit("endpoint.copy.0123456789abcdef.1.reply", true, ns, publisher);
            assert_eq!(reply, Err(NameRefusal::Reserved));
        }
    }
    assert_eq!(admit("com.example.copy", false, "com.example.copy", true), Ok(()));
    assert_eq!(admit("copyist", false, "copyist", true), Ok(()), "a component boundary");
}

