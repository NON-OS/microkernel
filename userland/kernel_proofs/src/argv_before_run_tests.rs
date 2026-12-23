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

//! The arguments of a process are set inside its spawn, before it is queued to
//! run, never after the spawn returns: set after, they raced its first
//! instruction, and on KVM an install read none and ran in the heap of a program.
//! So `set_argv` is called by the admit step of the spawn, the install of a local build,
//! an admitted copy install and the admission of the terminal run alone, and
//! each comes before the run queue (those of a local build:
//! process::local_build::spawn_tests).

use std::fs;
use std::path::{Path, PathBuf};

const INSTALL: &str =
    include_str!("../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs");
const ADMIT: &str =
    include_str!("../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/admit.rs");
const TERMINAL_ADMIT: &str = include_str!("../../../src/userspace/capsule_linux/terminal/admit.rs");
const COPY: &str =
    include_str!("../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs");

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("readable source tree") {
        let p = e.expect("entry").path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn sets_argv(text: &str) -> bool {
    let call = |l: &&str| l.contains("set_argv(") && !l.contains("fn set_argv(");
    text.lines().filter(|l| !l.trim_start().starts_with("//")).any(|l| call(&l))
}

#[test]
fn only_the_spawn_sets_a_process_arguments() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    let mut callers: Vec<String> = files
        .iter()
        .filter(|p| sets_argv(&fs::read_to_string(p).expect("a source file")))
        .map(|p| p.strip_prefix(&root).expect("under src").display().to_string())
        .collect();
    callers.sort();
    let admit = "kernel_core/process_spawn/capsule_spawn/runner/install/admit.rs";
    let copy = "kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs";
    let local = "kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs";
    assert_eq!(callers, [admit, copy, local, "userspace/capsule_linux/terminal/admit.rs"]);
}

#[test]
fn the_arguments_are_set_before_the_process_is_queued() {
    let step = "super::admit::admit(params, pid)?;";
    let admit = INSTALL.find(step).expect("the admit step") + step.len();
    let queued = INSTALL.find("crate::sched::add_to_run_queue(pid);").expect("the run queue");
    assert!(admit < queued, "the process is queued before it has its arguments");
    assert!(!INSTALL[admit..queued].contains('?'), "a step between them can fail");
    // A refused argv fails the spawn: the process never runs with none.
    assert!(ADMIT.contains("argv_held(crate::process::set_argv(pid, argv.clone()))?;"));
    assert!(ADMIT.contains("held.then_some(()).ok_or(SpawnError::Argv)"));
    let run = "argv_held(crate::userspace::capsule_linux::admit_terminal_run(params.name, pid))";
    assert!(ADMIT.contains(run), "a refused terminal request ignored");
    assert!(
        TERMINAL_ADMIT.contains("    crate::process::set_argv(pid, argv)\n}"),
        "the answer lost"
    );
}

#[test]
fn an_admitted_copy_has_its_arguments_before_it_is_queued() {
    let step = "super::admit::argv_held(crate::process::set_argv(pid, params.argv.clone()))?;";
    let argv = COPY.find(step).expect("the arguments of the copy") + step.len();
    let queued = COPY.find("crate::sched::add_to_run_queue(pid);").expect("the copy's run queue");
    assert!(argv < queued, "the copy is queued before it has its arguments");
    assert!(!COPY[argv..queued].contains('?'), "a step between them can fail");
}
