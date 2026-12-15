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

//! The second step of the tool form (src/security/local_build/tool_again.rs)
//! over a fake process table: each read in its order, each refusal its
//! errno, no read made after a refusal, and the run read again the very
//! run step 1 held the root below.

use super::root_cases::{RUN, WORD};
use super::tool_again_fake::{ask, good, Fake, HELD, ORDER};
use crate::security::local_build::rules::{CORE_EXEC, FILE_SYSTEM, IPC, NETWORK, PROCESS_SPAWN};
use crate::security::local_build::tool_admit::{step_one, EAGAIN, EPERM};
use crate::security::local_build::tool_again::{step_two, Second, EACCES};
use crate::security::local_build::tool_trees::tree_of_name;
use crate::syscall::microkernel::errnos::ERRNO_ACCES;

#[test]
fn a_live_caller_of_the_same_run_is_admitted_with_every_read_once_in_order() {
    let (got, log) = ask(&good(), IPC);
    let (tree, root) = (tree_of_name("tool.cc-test").expect("cc-test"), format!("{RUN}/child/k"));
    assert_eq!(got, Ok(Second { caps: CORE_EXEC | IPC, authority: 7, tree, root }));
    assert_eq!(log, ORDER);
}

#[test]
fn each_read_refused_alone_answers_its_errno_and_stops_the_rest() {
    let rows: [(Fake, i64, usize); 8] = [
        (Fake { parent: false, ..good() }, EPERM, 1),
        (Fake { rule: false, ..good() }, EPERM, 2),
        (Fake { limit: false, ..good() }, EAGAIN, 3),
        (Fake { run: None, ..good() }, EPERM, 4),
        (Fake { auth: None, ..good() }, EACCES, 5),
        (Fake { held: None, ..good() }, EPERM, 6),
        (Fake { held: Some(HELD & !CORE_EXEC), ..good() }, EPERM, 6),
        (Fake { held: Some(HELD & !PROCESS_SPAWN), ..good() }, EPERM, 6),
    ];
    for (f, errno, reads) in rows {
        let (got, log) = ask(&f, 0);
        assert_eq!(got.err(), Some(errno), "{log:?}");
        assert_eq!(log, ORDER[..reads], "{errno}");
    }
}

#[test]
fn with_two_reads_refused_the_earlier_answers() {
    let bad = [
        Fake { parent: false, ..good() },
        Fake { rule: false, ..good() },
        Fake { limit: false, ..good() },
        Fake { run: Some(None), ..good() },
        Fake { auth: None, ..good() },
        Fake { held: None, ..good() },
    ];
    let want = [EPERM, EPERM, EAGAIN, EPERM, EACCES, EPERM];
    for i in 0..bad.len() {
        for j in i + 1..bad.len() {
            let mut f = bad[i].clone();
            let b = &bad[j];
            match j {
                1 => f.rule = b.rule,
                2 => f.limit = b.limit,
                3 => f.run = b.run.clone(),
                4 => f.auth = b.auth,
                _ => f.held = b.held,
            }
            assert_eq!(ask(&f, 0).0.err(), Some(want[i]), "rows {i} and {j}");
        }
    }
}

#[test]
fn only_the_run_of_step_one_is_taken_again() {
    let other = [
        None,
        Some(None),
        Some(Some(format!("{WORD}.31"))),
        Some(Some(format!("{WORD}.2"))),
        Some(Some("/tmp/rustc/00000000000000ab.3".to_string())),
        Some(Some(format!("{RUN}/child/k"))),
        Some(Some("/".to_string())),
        Some(Some("/tmp/cc".to_string())),
    ];
    for run in other {
        let (got, log) = ask(&Fake { run: run.clone(), ..good() }, 0);
        assert_eq!(got.err(), Some(EPERM), "{run:?}");
        assert_eq!(log, ORDER[..4], "{run:?}");
    }
    for run in [format!("{RUN}/."), format!("{RUN}/"), format!("{RUN}/x/..")] {
        assert!(ask(&Fake { run: Some(Some(run)), ..good() }, 0).0.is_ok());
    }
}

#[test]
fn the_console_grants_are_held_to_the_ceiling_and_the_caller() {
    assert_eq!(ask(&good(), NETWORK).0.err(), Some(EPERM));
    let lacking = Fake { held: Some(HELD & !IPC), ..good() };
    assert_eq!(ask(&lacking, IPC).0.err(), Some(EPERM));
    assert_eq!(ask(&lacking, 0).0.map(|s| s.caps), Ok(CORE_EXEC));
    assert_eq!(ask(&good(), FILE_SYSTEM).0.map(|s| s.caps), Ok(CORE_EXEC | FILE_SYSTEM));
    assert_eq!(EACCES, ERRNO_ACCES);
}

#[test]
fn a_run_in_no_tree_is_eperm() {
    let run = "/srv/x/00000000000000ab.3";
    let kid = format!("{run}/child/k");
    let f = step_one(false, CORE_EXEC, HELD, Some(run), 9, || Ok(kid.clone().into_bytes()));
    let f = f.expect("the root rule names no tree");
    let live = Fake { run: Some(Some(run.to_string())), ..good() };
    assert_eq!(step_two(&live, &f, 0).err(), Some(EPERM));
    assert_eq!(*live.log.borrow(), ORDER);
}
