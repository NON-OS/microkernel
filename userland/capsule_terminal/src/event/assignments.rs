// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `NAME=VALUE` words in front of a command, found before any expansion
//! (`nonos_shell::start_lead`). Alone they set variables
//! of the shell, which stay in it unless exported; before a command they are
//! the extra environment of that one start (`State.start_env`), never stored.

use alloc::vec::Vec;

use nonos_shell::start_env::assign;
use nonos_shell::start_lead::value;

use crate::term::state::State;

/// What is left of a statement once its leading assignments are taken.
pub(super) enum Lead {
    /// A command to run, its assignments in `State.start_env`.
    Run,
    /// Nothing more to run, with whether the assignments held.
    Done(bool),
}

/// Takes `lead`, each value one word however it is quoted: into the
/// variables when `alone`, else into the environment of this start.
pub(super) fn take(state: &mut State, lead: &[(&[u8], &[u8])], alone: bool, status: i32) -> Lead {
    state.start_env.clear();
    if lead.is_empty() {
        return Lead::Run;
    }
    let values: Vec<(&[u8], Vec<u8>)> =
        lead.iter().map(|(name, typed)| (*name, value(typed, &state.vars, status))).collect();
    let held = if alone { &mut state.vars } else { &mut state.start_env };
    if let Err(why) = values.iter().try_for_each(|(name, value)| assign(held, name, value)) {
        state.start_env.clear();
        state.scrollback.push_error(why);
        return Lead::Done(false);
    }
    if alone {
        Lead::Done(true)
    } else {
        Lead::Run
    }
}
