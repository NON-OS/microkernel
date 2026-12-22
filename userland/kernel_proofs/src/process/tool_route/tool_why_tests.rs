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

//! The name of each refusal of the second step of the tool form
//! (src/security/local_build/tool_why.rs): each read refused names its own
//! check and answers the errno the step answered before it was named, its
//! line is fixed text, and the kernel prints that line where it refuses
//! (from_vfs/load/tool_child.rs, local_proof.rs).

use super::super::local_build::body;
use super::tool_again_fake::{first, good, Fake, HELD};
use crate::security::local_build::rules::{CORE_EXEC, NETWORK};
use crate::security::local_build::tool_admit::{EAGAIN, EINVAL, EPERM};
use crate::security::local_build::tool_again::{step_two, step_two_why, EACCES};
use crate::security::local_build::tool_why::Why;

const CHILD: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_child.rs"
);
const PROOF: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs"
);
const ALL: [Why; 8] = [
    Why::Parent,
    Why::StartRule,
    Why::Limit,
    Why::Run,
    Why::Root,
    Why::NoRoot,
    Why::Caps,
    Why::Tree,
];

#[test]
fn each_read_refused_names_its_check_and_keeps_its_errno() {
    let other_run = Some(Some("/tmp/cc".to_string()));
    let rows: [(Fake, u64, Why, i64); 9] = [
        (Fake { parent: false, ..good() }, 0, Why::Parent, EPERM),
        (Fake { rule: false, ..good() }, 0, Why::StartRule, EPERM),
        (Fake { limit: false, ..good() }, 0, Why::Limit, EAGAIN),
        (Fake { run: other_run, ..good() }, 0, Why::Run, EPERM),
        (Fake { auth: None, ..good() }, 0, Why::NoRoot, EACCES),
        (Fake { held: None, ..good() }, 0, Why::Caps, EPERM),
        (Fake { held: Some(HELD & !CORE_EXEC), ..good() }, 0, Why::Caps, EPERM),
        (good(), NETWORK, Why::Caps, EPERM),
        (Fake { tree: None, ..good() }, 0, Why::Tree, EPERM),
    ];
    for (f, grants, why, errno) in rows {
        assert_eq!(step_two_why(&f, &first(), grants).err(), Some(why), "{why:?}");
        assert_eq!(step_two(&f, &first(), grants).err(), Some(errno), "{why:?}");
        assert_eq!(why.errno(), errno, "{why:?}");
    }
    assert_eq!(Why::Root.errno(), EINVAL);
    assert!(step_two_why(&good(), &first(), 0).is_ok());
}

#[test]
fn each_line_is_fixed_text_naming_one_check() {
    for (i, why) in ALL.iter().enumerate() {
        let line = why.line(7, 0x30);
        assert!(line.starts_with("[CAP-DENY] tool spawn: "), "{line}");
        assert!(line.ends_with(" (pid=7 caps=0x30)"), "{line}");
        assert!(line.bytes().all(|b| (b' '..=b'~').contains(&b)), "{line}");
        assert!(ALL[i + 1..].iter().all(|o| o.says() != why.says()), "{why:?} said twice");
    }
    let local = "const NO_ROOT: &str = \"no local root enrolled (Setup kept to NONOS software)\";";
    assert!(PROOF.contains(local), "the local form says it the same way");
    assert!(Why::NoRoot
        .line(1, 0)
        .contains("no local root enrolled (Setup kept to NONOS software)"));
}

#[test]
fn the_kernel_prints_the_line_where_step_two_refuses() {
    let spawn = body(CHILD, "pub(crate) fn spawn_tool_child(");
    let call = "    let second = step_two_why(&live, first, grants)\n        \
                .map_err(|why| tool_refused(why, caller, first.caps | grants))?;";
    assert!(spawn.contains(call), "every refusal of step two goes through its line");
    assert!(!CHILD.contains("step_two("), "the errno alone names no check");
    let refused =
        body(PROOF, "pub(super) fn tool_refused(why: Why, caller: u32, caps: u64) -> i64 {");
    let print =
        "    crate::sys::serial::println(why.line(caller, caps).as_bytes());\n    why.errno()";
    assert!(refused.ends_with(print), "{refused}");
}
