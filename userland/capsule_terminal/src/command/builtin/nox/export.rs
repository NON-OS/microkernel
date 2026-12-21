// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `export NAME=VALUE` sets a variable and marks it for every program this
//! Terminal starts; `export NAME` marks one that is set. `env`, and `export`
//! alone, list what a start is given: HOME and what was exported, never a
//! variable only set (`nonos_shell::start_env`).

use nonos_shell::start_env::{environment, export};

use crate::term::state::State;

pub fn run(state: &mut State, args: &[&[u8]]) -> bool {
    if args.is_empty() {
        return list(state);
    }
    for word in args {
        if let Err(why) = export(&mut state.vars, &mut state.exported, word) {
            state.scrollback.push_error(why);
            return false;
        }
    }
    true
}

pub fn list(state: &mut State) -> bool {
    match environment(&state.vars, &state.exported, &[]) {
        Ok(words) => {
            for word in &words {
                state.scrollback.push_line(word);
            }
            true
        }
        Err(why) => {
            state.scrollback.push_error(why);
            false
        }
    }
}
