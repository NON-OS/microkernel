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

//! The word of the tool form that takes no console grant (ADR 0006, the
//! children page; src/security/local_build/no_grant.rs): the child is held
//! to the caps asked less FileSystem, and no grant of its image reaches it,
//! through both steps as the kernel runs them; the word is the tool form
//! alone (form_word_tests.rs).

use super::super::local_build::{at, body};
use super::root_cases::{admitted, RUN};
use super::tool_again_fake::{good, HELD};
use crate::security::local_build::no_grant::{asked, taken};
use crate::security::local_build::rules::{CORE_EXEC, FILE_SYSTEM, IPC, LOCAL_CEILING, MEMORY};
use crate::security::local_build::tool_admit::step_one;
use crate::security::local_build::tool_again::step_two;

const TOOL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/tool.rs");
const NAMED: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/named.rs");
const CHILD: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_child.rs"
);

/// The caps a start with the word, asking `requested` with `grants` given
/// to its image, starts its child with.
fn started(no_grant: bool, requested: u64, grants: u64) -> Result<u64, i64> {
    let (root, _) = &admitted()[0];
    let ask = asked(no_grant, requested);
    let first = step_one(false, ask, HELD, Some(RUN), root.len() as u32, || Ok(root.clone()))?;
    step_two(&good(), &first, taken(no_grant, grants)).map(|s| s.caps)
}

#[test]
fn a_macro_asking_the_ceiling_starts_with_coreexec_ipc_and_memory() {
    assert_eq!(LOCAL_CEILING, 0x59);
    assert_eq!(started(true, LOCAL_CEILING, LOCAL_CEILING), Ok(CORE_EXEC | IPC | MEMORY));
    assert_eq!(started(true, LOCAL_CEILING, 0), Ok(0x19));
    assert_eq!(started(false, CORE_EXEC, FILE_SYSTEM), Ok(CORE_EXEC | FILE_SYSTEM));
}

#[test]
fn the_word_never_gives_filesystem() {
    for requested in 0..=LOCAL_CEILING {
        for grants in [0, FILE_SYSTEM, LOCAL_CEILING, u64::MAX] {
            assert_eq!(asked(true, requested), requested & !FILE_SYSTEM);
            assert_eq!(taken(true, grants), 0);
            assert_eq!(asked(false, requested), requested);
            assert_eq!(taken(false, grants), grants);
            if let Ok(caps) = started(true, requested & LOCAL_CEILING, grants & LOCAL_CEILING) {
                assert_eq!(caps & FILE_SYSTEM, 0, "asked {requested:#x}, granted {grants:#x}");
            }
        }
    }
}

#[test]
fn the_tool_start_asks_with_the_word_and_takes_no_grant_with_it() {
    let start = body(TOOL, "pub(super) fn start(");
    let word = at(start, "let no_grant = req.reserved & super::form::NO_GRANT != 0;");
    let ask = at(start, "no_grant::asked(no_grant, req.requested_caps);");
    let one = at(start, "tool_step_one(caller, asked, len, read_root)?;");
    assert!(word < ask && ask < one);
    assert!(start.contains("let image = (&elf[..], None, no_grant);"));
    assert!(!start.contains("req.requested_caps, len"), "the raw ask reaches step one");
    let child = body(CHILD, "pub(crate) fn spawn_tool_child(");
    assert!(child.contains("(elf, image, no_grant): (&[u8], Option<&str>, bool),"));
    assert!(child.contains("let grants = taken(no_grant, crate::security::dev_grants::granted("));
    assert_eq!(child.matches("granted(").count(), 1);
    assert!(NAMED.contains("let bytes = (image.bytes, Some(image.name), false);"));
}
