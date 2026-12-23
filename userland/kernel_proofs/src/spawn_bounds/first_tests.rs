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

//! The first answer of each child form of `MkProcSpawn` (from_vfs/load),
//! read in the order its source makes the checks and run against callers
//! that fail several at once: the process of the caller gone answers EPERM
//! before the bound (EAGAIN), the manifest (EINVAL) and the slot (EBUSY),
//! the same in every form.

use crate::syscall::microkernel::errnos::{ERRNO_AGAIN, ERRNO_BUSY, ERRNO_INVAL, ERRNO_PERM};

const ERRNO: &str = include_str!("../../../../src/syscall/microkernel/proc_spawn/errno.rs");
const FORMS: [(&str, &str, &str); 4] = [
    ("signed", "fn spawn_child(", include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs")),
    ("local", "fn spawn_local_child(", include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs")),
    ("release", "fn spawn_release_child(", include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs")),
    ("copy", "fn spawn_copy_child(", include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs")),
];

/// What a caller fails: its process gone, its bound full, its manifest
/// bad or its image empty, the slot of the program taken.
#[derive(Clone, Copy)]
struct Caller {
    gone: bool,
    full: bool,
    bad: bool,
    busy: bool,
}

/// The checks of a form, in the order of its source, each with whether it
/// refuses `c` and its answer (proc_spawn/errno.rs).
fn checks(body: &str, c: Caller) -> Vec<(usize, bool, i64)> {
    let sites = [
        ("own_process().ok_or(LoadError::BeyondParent)?", c.gone, ERRNO_PERM),
        ("child_limits::check(", c.full, ERRNO_AGAIN),
        ("decode_manifest(", c.bad, ERRNO_INVAL),
        ("elf.is_empty()", c.bad, ERRNO_INVAL),
        ("slot::free(", c.busy, ERRNO_BUSY),
    ];
    let mut found: Vec<_> = sites
        .iter()
        .flat_map(|(m, r, e)| body.match_indices(m).map(move |(i, _)| (i, *r, *e)))
        .collect();
    found.sort_by_key(|(i, _, _)| *i);
    found
}

/// The answer of the form to `c`: that of the first check that refuses it.
fn first(body: &str, c: Caller) -> Option<i64> {
    checks(body, c).into_iter().find(|(_, refuses, _)| *refuses).map(|(_, _, e)| e)
}

fn body<'a>(text: &'a str, head: &str) -> &'a str {
    let start = text.find(head).expect("the form");
    let len = text[start..].find("\n}\n").expect("its end");
    &text[start..start + len]
}

#[test]
fn every_form_answers_eperm_first_for_a_caller_whose_process_is_gone() {
    let all = Caller { gone: true, full: true, bad: true, busy: true };
    for (form, head, text) in FORMS {
        let body = body(text, head);
        assert_eq!(body.matches("own_process().ok_or(LoadError::BeyondParent)?").count(), 1);
        assert_eq!(first(body, all), Some(ERRNO_PERM), "{form}");
        let here = Caller { gone: false, ..all };
        assert_eq!(first(body, here), Some(ERRNO_AGAIN), "{form}: then the bound");
        let room = Caller { full: false, ..here };
        assert_eq!(first(body, room), Some(ERRNO_INVAL), "{form}: then the manifest or image");
    }
    let signed = body(FORMS[0].2, FORMS[0].1);
    let only_busy = Caller { gone: false, full: false, bad: false, busy: true };
    assert_eq!(first(signed, only_busy), Some(ERRNO_BUSY));
}

#[test]
fn the_answers_are_those_of_the_errno_map() {
    for arm in [
        "LoadError::ReservedName | LoadError::BeyondParent | LoadError::BeyondCeiling => ERRNO_PERM,",
        "LoadError::Busy => ERRNO_BUSY,",
        "LoadError::Limit => ERRNO_AGAIN,",
    ] {
        assert!(ERRNO.contains(arm), "{arm}");
    }
    let flat: String = ERRNO.split_whitespace().collect();
    let invalid = "LoadError::Manifest|LoadError::EmptyImage|LoadError::FileRoot|LoadError::Args\
                   |LoadError::Spawn(SpawnError::Argv)=>ERRNO_INVAL,";
    assert!(flat.contains(&invalid.split_whitespace().collect::<String>()), "the EINVAL arm");
}
