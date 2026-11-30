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
//! Who a commit is made under: `user.name` and `user.email` from the
//! repository's config, over `$HOME/.gitconfig`, as git reads them.

extern crate alloc;

use alloc::format;
use alloc::string::String;

use nonos_git::{identity, IdentityError, Signature};

use crate::command::output::Output;
use crate::git::VfsStorage;
use crate::term::state::State;

use super::repo::{storage, GIT_DIR};
use crate::command::builtin::fs::pid;

/// The global config's path, `$HOME/.gitconfig`, or None when `$HOME` is
/// unset, as git then reads no global file.
pub(super) fn global_path(state: &State) -> Option<String> {
    let home = crate::term::cwd::home_var(state);
    if home.is_empty() {
        return None;
    }
    let home = core::str::from_utf8(home).ok()?.trim_end_matches('/');
    Some(format!("{home}/.gitconfig"))
}

/// Storage for absolute paths, such as the global config's.
pub(super) fn root_storage(state: &mut State) -> VfsStorage {
    VfsStorage::new(pid(state), "/")
}

/// The signature to commit under now, from the configs.
pub(super) fn lookup(state: &mut State) -> Result<Signature, IdentityError> {
    let repo = storage(state);
    let root = root_storage(state);
    let global = global_path(state);
    let id = identity(&repo, GIT_DIR, global.as_deref().map(|p| (&root, p)))?;
    Ok(Signature {
        name: id.name,
        email: id.email,
        when: nonos_libc::mk_time_millis().max(0) as u64 / 1000,
        offset_minutes: 0,
    })
}

/// The signature to commit under now, or None after saying why there is
/// none, in git's words. Nothing is guessed from the host: an identity no
/// config gives is refused, as git refuses it with `user.useConfigOnly`.
pub(super) fn signature(state: &mut State) -> Option<Signature> {
    match lookup(state) {
        Ok(who) => Some(who),
        Err(e) => {
            explain(state, &e);
            None
        }
    }
}

/// Why there is no identity, as git says it.
pub(super) fn explain(state: &mut State, why: &IdentityError) {
    let mut out = Output::new(&mut state.scrollback);
    match why {
        IdentityError::Unset { .. } => {
            for line in [
                "Author identity unknown",
                "",
                "*** Please tell me who you are.",
                "",
                "Run",
                "",
                "  git config --global user.email \"you@example.com\"",
                "  git config --global user.name \"Your Name\"",
                "",
                "to set your account's default identity.",
                "Omit --global to set the identity only in this repository.",
                "",
                "fatal: no email was given and auto-detection is disabled",
            ] {
                out.writeln(line.as_bytes());
            }
        }
        IdentityError::EmptyName => {
            out.writeln(b"fatal: name consists only of disallowed characters");
        }
        IdentityError::Config { path, line } => {
            let text = format!("fatal: bad config line {line} in file {path}");
            out.writeln(text.as_bytes());
        }
    }
}
