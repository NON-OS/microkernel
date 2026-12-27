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

//! node under npm's script: the script's box has no JIT, so the node it
//! starts runs in a box without JIT and is told to run jitless, which on
//! Linux makes no page both written and run (traced with strace, npm
//! --version 10.9.9: 2 such mprotects with JIT, none with --jitless). Node
//! typed directly keeps the JIT of its box and its environment as it was.

use super::exec_jit::told;
use crate::app::choose::choose;
use crate::app::identity::AppIdentity;
use nonos_linux_policy::mask::{EXEC, FILES_HOME, JIT, TTY};
use nonos_linux_policy::{unlisted, LinuxAppPolicy};

const NODE_BOX: u64 = FILES_HOME | EXEC | TTY | JIT;

fn env(words: &[&str]) -> Vec<Vec<u8>> {
    words.iter().map(|w| w.as_bytes().to_vec()).collect()
}

fn node() -> AppIdentity {
    AppIdentity::of(LinuxAppPolicy { mask: NODE_BOX, ..unlisted([1; 32]) })
}

#[test]
fn node_under_the_npm_script_is_told_to_run_jitless() {
    let npm = AppIdentity::of(choose(&[2; 32], &[], None).unwrap());
    let next = npm.exec(&node());
    assert_eq!(next.mask & JIT, 0);
    assert_eq!(
        told(next.mask, env(&["HOME=/home/me"])),
        env(&["HOME=/home/me", "NODE_OPTIONS=--jitless"])
    );
}

#[test]
fn node_typed_keeps_its_jit_and_its_environment() {
    let typed = node();
    assert_eq!(typed.mask, NODE_BOX);
    let given = env(&["HOME=/home/me", "NODE_OPTIONS=--max-old-space-size=512"]);
    assert_eq!(told(typed.mask, given.clone()), given);
}

#[test]
fn options_a_person_gave_are_kept_and_jitless_is_added_once() {
    let no_jit = FILES_HOME | EXEC | TTY;
    assert_eq!(
        told(no_jit, env(&["NODE_OPTIONS=--max-old-space-size=512"])),
        env(&["NODE_OPTIONS=--max-old-space-size=512 --jitless"])
    );
    assert_eq!(told(no_jit, env(&["NODE_OPTIONS=--jitless"])), env(&["NODE_OPTIONS=--jitless"]));
    assert_eq!(told(no_jit, env(&["NODE_OPTIONS="])), env(&["NODE_OPTIONS=--jitless"]));
    // A word that only begins the same is not the flag.
    assert_eq!(
        told(no_jit, env(&["NODE_OPTIONS=--jitless-x"])),
        env(&["NODE_OPTIONS=--jitless-x --jitless"])
    );
}

#[test]
fn a_program_that_is_not_node_only_gains_a_variable_it_does_not_read() {
    let gcc = FILES_HOME | EXEC | TTY;
    assert_eq!(told(gcc, Vec::new()), env(&["NODE_OPTIONS=--jitless"]));
}
