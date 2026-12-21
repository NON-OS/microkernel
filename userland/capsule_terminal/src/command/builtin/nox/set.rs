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

use alloc::vec::Vec;

use nonos_shell::start_env::{assign, is_var_name, NOT_A_NAME};

use crate::term::state::State;

// `set` with no args lists variables; `set NAME VALUE...` defines or
// updates one. Values may contain spaces (join the remaining args) or
// be quoted. Expanded later as $NAME. False when the variable was refused.
pub fn run(state: &mut State, args: &[&[u8]]) -> bool {
    if args.is_empty() {
        if state.vars.is_empty() {
            state.scrollback.push_line(b"(no variables)");
        }
        for (k, v) in &state.vars {
            let mut row = Vec::with_capacity(k.len() + v.len() + 1);
            row.extend_from_slice(k);
            row.push(b'=');
            row.extend_from_slice(v);
            state.scrollback.push_line(&row);
        }
        return true;
    }
    if args.len() < 2 {
        state.scrollback.push_error(b"usage: set <name> <value>");
        return false;
    }
    let name = args[0];
    let mut value = Vec::new();
    for (i, word) in args[1..].iter().enumerate() {
        if i > 0 {
            value.push(b' ');
        }
        value.extend_from_slice(word);
    }
    // The name and bounds of every variable, so one set here can be exported.
    let held =
        if is_var_name(name) { assign(&mut state.vars, name, &value) } else { Err(NOT_A_NAME) };
    held.map_err(|why| state.scrollback.push_error(why)).is_ok()
}
