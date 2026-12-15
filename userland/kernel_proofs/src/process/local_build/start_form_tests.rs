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

//! The form a request of `MkProcSpawn` names (proc_spawn/start_form.rs) is
//! the branch `run` in mod.rs takes for it: the same tests of the lengths,
//! in the same order, for every shape of the release bit and the lengths.

use super::{at, body};
use crate::security::local_build::start_rule::Form;

#[path = "../../../../../src/syscall/microkernel/proc_spawn/start_form.rs"]
mod start_form;

use start_form::start_form;

const SPAWN_CALL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/call.rs");

/// The branches of `run`, in its order, read from its source: the test of
/// each and the call it makes.
const BRANCHES: [(&str, &str); 4] = [
    ("if req.cert_len == 0 {\n        if release {", "return local::release(&req, &args, stdio);"),
    ("if req.manifest_len == 0 && req.trailer_len == 0 {", "return copy(&req, &args, stdio);"),
    ("        }\n        return local(&req, &args, stdio);", "return local(&req, &args, stdio);"),
    ("let cert = read_blob(Artifact::Cert", "spawn_child(artifacts"),
];

/// The branch `run` takes for a request past the form word and the start
/// rule, as BRANCHES reads it.
fn branch(release: bool, cert: u32, manifest: u32, trailer: u32) -> Form {
    match (cert == 0, release, manifest == 0 && trailer == 0) {
        (true, true, _) => Form::Release,
        (true, false, true) => Form::Copy,
        (true, false, false) => Form::Local,
        (false, _, _) => Form::Signed,
    }
}

#[test]
fn the_branches_of_run_are_in_the_order_the_form_reads() {
    let run = body(SPAWN_CALL, "fn run(");
    let named = at(run, "let form = start_form(tool, release, cert, manifest, trailer);");
    let mut last = at(run, "let _held = hold(&[");
    assert!(named < at(run, "check(form, ") && named < last, "the rule is asked of another form");
    for (test, call) in BRANCHES {
        let t = at(run, test);
        assert!(last < t && t <= at(run, call), "{test} is out of order");
        last = at(run, call);
    }
}

#[test]
fn the_form_named_for_each_shape_is_the_branch_taken() {
    for release in [false, true] {
        for cert in [0, 64] {
            for manifest in [0, 9] {
                for trailer in [0, 32] {
                    let named = start_form(false, release, cert, manifest, trailer);
                    assert_eq!(named, branch(release, cert, manifest, trailer));
                }
            }
        }
    }
}

#[test]
fn the_tool_form_is_named_whatever_the_lengths() {
    for (cert, manifest, trailer) in [(0, 9, 0), (0, 0, 0), (64, 9, 32)] {
        assert_eq!(start_form(true, false, cert, manifest, trailer), Form::Tool);
    }
}
