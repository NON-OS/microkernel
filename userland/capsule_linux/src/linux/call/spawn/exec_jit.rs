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

//! A program that runs in a box without JIT is told so in the variable V8
//! reads: `--jitless` added to NODE_OPTIONS when the box the exec gives has
//! no JIT. V8 then runs its interpreter and the builtins of its own image
//! and asks for no page both written and run, which the box would refuse
//! (MkMprotect EACCES), so node started by npm's script, whose box is its
//! own and has no JIT, runs instead of dying. Nothing is widened: the box is
//! the one the script and the program were given (identity_exec.rs), and a
//! program whose box holds JIT, node typed by a person, is left as it is.
//! Pure.

use alloc::vec::Vec;

use nonos_linux_policy::mask::{grants, JIT};

const KEY: &[u8] = b"NODE_OPTIONS=";
const JITLESS: &[u8] = b"--jitless";

/// `env` for a program that will run with `mask`.
pub fn told(mask: u64, mut env: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    if grants(mask, JIT) {
        return env;
    }
    match env.iter().position(|v| v.starts_with(KEY)) {
        Some(i) => {
            let has = env[i][KEY.len()..].split(|b| *b == b' ').any(|w| w == JITLESS);
            if !has {
                let v = &mut env[i];
                if v.len() > KEY.len() {
                    v.push(b' ');
                }
                v.extend_from_slice(JITLESS);
            }
        }
        None => env.push([KEY, JITLESS].concat()),
    }
    env
}
