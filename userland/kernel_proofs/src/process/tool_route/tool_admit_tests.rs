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

//! Step 1 of the tool form (src/security/local_build/tool_admit.rs) in its
//! order: the live children (EAGAIN), the caps (EPERM), the bound of the
//! one copy made before the hold (EINVAL), the root read (its errno), the
//! root (EINVAL). A later refusal never answers an earlier case, and the
//! root is not read before the caps pass.

use std::cell::Cell;

use super::root_cases::{admitted, step_one as at_or_above, RUN};
use crate::security::local_build::named_word::ROOT_MAX;
use crate::security::local_build::rules::{
    CORE_EXEC, DEBUG, FILE_SYSTEM, LOCAL_CEILING, LOCAL_SIGN, NETWORK, PROCESS_SPAWN,
};
use crate::security::local_build::tool_admit::{step_one, First, UNHELD_MAX};
use crate::security::local_build::tool_admit::{EAGAIN, EINVAL, EPERM};
use crate::syscall::microkernel::errnos::{ERRNO_AGAIN, ERRNO_INVAL, ERRNO_PERM};

/// A tool holding the ceiling, ProcessSpawn and LocalSign.
const HELD: u64 = LOCAL_CEILING | PROCESS_SPAWN | LOCAL_SIGN;
const ASKED: u64 = CORE_EXEC | FILE_SYSTEM;

type Got = (Result<First, i64>, bool);

/// Step 1 over `root`, and whether the root was read.
fn run(over: bool, asked: u64, held: u64, run: Option<&str>, root: &[u8]) -> Got {
    let read = Cell::new(false);
    let got = step_one(over, asked, held, run, root.len() as u32, || {
        read.set(true);
        Ok(root.to_vec())
    });
    (got, read.get())
}

#[test]
fn a_tool_past_its_children_is_eagain_before_its_caps_and_root() {
    for asked in [ASKED, NETWORK, DEBUG | CORE_EXEC] {
        for root in [&b"/"[..], b"", RUN.as_bytes()] {
            assert_eq!(run(true, asked, HELD, Some(RUN), root), (Err(EAGAIN), false));
            assert_eq!(run(true, asked, 0, None, root), (Err(EAGAIN), false));
        }
    }
}

#[test]
fn caps_past_the_ceiling_or_the_caller_are_eperm_before_the_root_is_read() {
    for cap in [NETWORK, DEBUG, LOCAL_SIGN, PROCESS_SPAWN] {
        assert_eq!(run(false, ASKED | cap, u64::MAX, Some(RUN), b"/"), (Err(EPERM), false));
    }
    let lacking = HELD & !FILE_SYSTEM;
    assert_eq!(run(false, ASKED, lacking, Some(RUN), b"/"), (Err(EPERM), false));
    let no_spawn = HELD & !PROCESS_SPAWN;
    assert_eq!(run(false, CORE_EXEC, no_spawn, Some(RUN), b"/"), (Err(EPERM), false));
}

#[test]
fn good_caps_and_a_root_at_or_above_the_child_tree_are_einval() {
    for root in at_or_above() {
        assert_eq!(run(false, ASKED, HELD, Some(RUN), root.as_bytes()), (Err(EINVAL), true));
    }
    assert_eq!(run(false, ASKED, HELD, None, b"/x/child/k"), (Err(EINVAL), true));
}

#[test]
fn a_read_error_is_answered_as_read() {
    for e in [-14, -12, EINVAL] {
        let got = step_one(false, ASKED, HELD, Some(RUN), 9, || Err(e));
        assert_eq!(got, Err(e));
    }
}

#[test]
fn an_admitted_root_gives_the_caps_the_run_and_the_root_normalized() {
    for (asked, want) in admitted() {
        for caller in [RUN.to_string(), format!("{RUN}/."), format!("{RUN}/")] {
            let (got, read) = run(false, ASKED, HELD, Some(&caller), &asked);
            assert!(read);
            let first = First { caps: ASKED, run: RUN.to_string(), root: want.clone() };
            assert_eq!(got, Ok(first));
        }
    }
}

#[test]
fn the_copy_before_the_hold_is_bounded_before_it_is_made() {
    for len in [0, UNHELD_MAX + 1, u32::MAX] {
        let read = Cell::new(false);
        let got = step_one(false, ASKED, HELD, Some(RUN), len, || {
            read.set(true);
            Ok(Vec::new())
        });
        assert_eq!((got, read.get()), (Err(EINVAL), false), "{len}");
    }
    let read = Cell::new(false);
    let _ = step_one(false, ASKED, HELD, Some(RUN), UNHELD_MAX, || {
        read.set(true);
        Err(-14)
    });
    assert!(read.get(), "a root of UNHELD_MAX bytes is read");
    assert_eq!(UNHELD_MAX, 4096 + 32, "a root, and a name with it");
    const { assert!(ROOT_MAX <= UNHELD_MAX) };
}

#[test]
fn each_refusal_is_its_linux_errno() {
    assert_eq!((EPERM, EAGAIN, EINVAL), (ERRNO_PERM, ERRNO_AGAIN, ERRNO_INVAL));
    assert_eq!((EPERM, EAGAIN, EINVAL), (-1, -11, -22));
}
