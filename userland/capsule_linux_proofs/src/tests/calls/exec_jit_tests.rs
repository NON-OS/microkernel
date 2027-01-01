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

//! V8 is told to run jitless however it starts: node typed, whose box holds
//! JIT, asked for its 512 MiB code range written and run at once, was
//! refused and ended itself. With --jitless it makes no such request (traced
//! with strace on Linux, node 26.15.1: 1 such mprotect without the flag,
//! none with it).

use super::exec_jit::told;

fn env(words: &[&str]) -> Vec<Vec<u8>> {
    words.iter().map(|w| w.as_bytes().to_vec()).collect()
}

#[test]
fn a_program_is_told_to_run_jitless() {
    assert_eq!(told(env(&["HOME=/home/me"])), env(&["HOME=/home/me", "NODE_OPTIONS=--jitless"]));
    assert_eq!(told(Vec::new()), env(&["NODE_OPTIONS=--jitless"]));
}

#[test]
fn a_program_is_told_at_its_start_as_at_an_exec() {
    let start = include_str!("../../../../capsule_linux/src/linux/start_guest.rs");
    let told = start
        .find("let env = super::call::spawn::exec_jit::told(env);")
        .expect("told at its start");
    assert!(start[told..].contains("env"), "the environment told is the one it starts with");
    let exec = include_str!("../../../../capsule_linux/src/linux/call/spawn/exec.rs");
    let told = exec.find("let env = super::exec_jit::told(env);").expect("told at an exec");
    assert!(exec[told..].contains("load_over(guest, pid, &program, &env)"));
}

#[test]
fn options_a_person_gave_are_kept_and_jitless_is_added_once() {
    assert_eq!(
        told(env(&["NODE_OPTIONS=--max-old-space-size=512"])),
        env(&["NODE_OPTIONS=--max-old-space-size=512 --jitless"])
    );
    assert_eq!(told(env(&["NODE_OPTIONS=--jitless"])), env(&["NODE_OPTIONS=--jitless"]));
    assert_eq!(told(env(&["NODE_OPTIONS="])), env(&["NODE_OPTIONS=--jitless"]));
    // A word that only begins the same is not the flag.
    assert_eq!(
        told(env(&["NODE_OPTIONS=--jitless-x"])),
        env(&["NODE_OPTIONS=--jitless-x --jitless"])
    );
}
