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
//! holds the root of the child strictly below the run it read again, and
//! takes the tool tree from the record its install wrote of the signed
//! namespace, never from the path of the run.

use super::root_cases::{admitted, step_one as at_or_above, RUN};
use super::tool_again_fake::{first, good, Fake, HELD, ORDER};
use crate::security::local_build::rules::CORE_EXEC;
use crate::security::local_build::tool_admit::{step_one, First, EINVAL, EPERM};
use crate::security::local_build::tool_again::{step_two, tool_line};
use crate::security::local_build::tool_trees::{run_root, tree_of_name};

/// Step two over `f` with `first` as step 1 handed it, and its reads.
fn again(f: &Fake, first: &First) -> (Result<String, i64>, Vec<&'static str>) {
    (step_two(f, first, 0).map(|s| s.root), f.log.borrow().clone())
}

#[test]
fn the_root_started_is_the_root_of_step_one_for_every_admitted_root() {
    for (asked, want) in admitted() {
        let n = asked.len() as u32;
        let one = step_one(false, CORE_EXEC, HELD, Some(RUN), n, || Ok(asked.clone()));
        let one = one.expect("admitted");
        assert_eq!(again(&good(), &one).0, Ok(want));
    }
}

#[test]
fn a_root_at_or_above_the_child_tree_is_einval_in_step_two_too() {
    let mut forged: Vec<String> = at_or_above();
    forged.extend([format!("{RUN}/child/k/."), format!("{RUN}/tool/x"), "/tmp/cc".to_string()]);
    forged.push("/tmp/rustc/00000000000000ab.3/child/k".to_string());
    for root in forged {
        let one = First { root: root.clone(), ..first() };
        let (got, log) = again(&good(), &one);
        assert_eq!(got, Err(EINVAL), "{root}");
        assert_eq!(log, ORDER[..4], "no read after the root: {root}");
    }
}

#[test]
fn a_run_read_again_otherwise_answers_eperm_before_the_root() {
    let one = First { root: RUN.to_string(), ..first() };
    let other = Fake { run: Some(Some(format!("{RUN}/child/k"))), ..good() };
    assert_eq!(again(&other, &one).0, Err(EPERM));
}

#[test]
fn the_tree_is_the_recorded_tree_of_the_namespace_and_must_hold_the_run() {
    for tree in [None, tree_of_name("tool.rustc-test"), tree_of_name("tool.go-test")] {
        let f = Fake { tree, ..good() };
        let (got, log) = again(&f, &first());
        assert_eq!(got, Err(EPERM), "{tree:?}");
        assert_eq!(log, ORDER, "the tree is read last");
    }
    let rustc = tree_of_name("tool.rustc-test").expect("rustc-test");
    let run = run_root(rustc.tree, 0xab, 3);
    let kid = format!("{run}/child/k");
    let n = kid.len() as u32;
    let one = step_one(false, CORE_EXEC, HELD, Some(&run), n, || Ok(kid.clone().into_bytes()));
    let one = one.expect("a rustc-test run");
    let f = Fake { run: Some(Some(run.clone())), tree: Some(rustc), ..good() };
    let second = step_two(&f, &one, 0).expect("the rustc-test tree holds its run");
    assert_eq!(second.tree, rustc);
    let line = tool_line(second.tree, 9, "00", second.caps, None, &second.root);
    assert!(line.starts_with("[TOOL-START] tool=rustc-test pid=9 "), "{line}");
    let cc = Fake { run: Some(Some(run)), ..good() };
    assert_eq!(step_two(&cc, &one, 0).err(), Some(EPERM), "a cc-test record, a rustc run");
}
