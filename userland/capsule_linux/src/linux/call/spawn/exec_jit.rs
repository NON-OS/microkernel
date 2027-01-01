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

//! Every program is told, in the variable V8 reads, to make no code of its
//! own: `--jitless` is added to NODE_OPTIONS at its start and at each exec.
//! V8 asks for its whole code range written and run at once, which the
//! kernel gives no page (`wx_refused`, MkPeerProtect) whatever the box
//! holds, and it ends itself on that refusal. Told so, it runs its
//! interpreter and the builtins of its own image and asks for no such page.
//! A program that is not V8 only gains a variable it does not read. Pure.

use alloc::vec::Vec;

const KEY: &[u8] = b"NODE_OPTIONS=";
const JITLESS: &[u8] = b"--jitless";

/// `env` for a program about to start, in any box.
pub fn told(mut env: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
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
