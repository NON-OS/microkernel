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

//! The capsule name `install` takes, and the argv it hands the loaded program.

use alloc::vec::Vec;

use nonos_dev::start_blob;
use nonos_shell::start_env::environment;

use crate::term::state::State;

const TOO_LONG: &[u8] = b"the arguments pass what a program is given (4096 bytes)";

pub(super) fn valid_name(stem: &[u8]) -> bool {
    !stem.is_empty()
        && stem.len() <= 64
        && stem.iter().all(|&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

// argv[0] is the program name (the capsule stem), matching the POSIX
// convention upstream CLI parsers expect; the user args follow, after the
// start header with the environment of the Terminal. The installer hands
// the blob to the kernel as sent, so the header is the one of this start.
pub(crate) fn argv_blob(
    state: &State,
    name: &[u8],
    args: &[&[u8]],
) -> Result<Vec<u8>, &'static [u8]> {
    let env = environment(&state.vars, &state.exported, &state.start_env)?;
    let env: Vec<&[u8]> = env.iter().map(Vec::as_slice).collect();
    let words: Vec<&[u8]> = core::iter::once(name).chain(args.iter().copied()).collect();
    start_blob(None, &env, &words).ok_or(TOO_LONG)
}
