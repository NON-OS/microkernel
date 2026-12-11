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

//! The generation of the launch list moves when, and only when, its entries do,
//! and both requests reach their handlers.

use super::launch_list::LaunchList;

const DISPATCH: &str = include_str!("../../../capsule_desktop_shell/src/server/dispatch.rs");

#[test]
fn the_generation_moves_when_and_only_when_the_entries_do() {
    let mut l = LaunchList::new();
    let first = l.settle(b"\x01\x00\x0aCalculator");
    assert_eq!(first, 1, "the first list answered has generation 1, never 0");
    assert_eq!(l.settle(b"\x01\x00\x0aCalculator"), first, "the same entries keep it");
    // Calculator opened: its open flag moved, and so does the generation.
    let opened = l.settle(b"\x01\x01\x0aCalculator");
    assert_eq!(opened, 2);
    assert_eq!(l.settle(b"\x01\x01\x0aCalculator"), 2);
    assert_eq!(l.settle(b""), 3, "an empty list is a change too");
}

#[test]
fn an_empty_list_first_is_still_generation_one() {
    let mut l = LaunchList::new();
    assert_eq!(l.settle(b""), 1);
    assert_eq!(l.settle(b""), 1);
}

#[test]
fn both_ops_are_routed_to_their_handlers() {
    assert!(DISPATCH.contains(
        "OP_LAUNCH_LIST => handlers::launch_by_name::list(ctx, sender_pid, &req, body, tx),"
    ));
    let launch = DISPATCH.find("OP_LAUNCH => {").expect("OP_LAUNCH routed");
    assert!(DISPATCH[launch..].starts_with(
        "OP_LAUNCH => {\n            crate::state::person_input::request_begins(sender_pid);\n            handlers::launch_by_name::launch(ctx, sender_pid, &req, body, tx);"
    ));
}

const ENTRIES: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launch_by_name/entries.rs");

#[test]
fn an_installed_name_the_wire_refuses_is_left_out_not_the_list() {
    // launch_proto refused_push proves a refused push writes nothing.
    let installed = ENTRIES.split("installed_apps.iter()").nth(1).expect("installed");
    assert!(installed.contains("Ok(()) | Err(WireError::Label) => {}"));
    assert!(installed.contains("Err(_) => break,"));
    assert!(!installed.contains(")?;"), "no installed name fails the whole list");
}
