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
//! The origin a fetch or pull talks to, and the words for what went wrong.

extern crate alloc;

use alloc::format;

use nonos_git::{FetchError, RepoError};
use nonos_route_link::Route;
use nonos_tls::rtc_now;

use nonos_http::parse_url;

use crate::command::output::Output;
use crate::git::{Https, VfsStorage};
use crate::term::state::State;

use super::clone::say_failure;
use super::repo::GIT_DIR;

/// An HTTPS transport to the origin the clone recorded, or None with the
/// reason already written under `command`.
pub(super) fn origin(state: &mut State, s: &VfsStorage, command: &str) -> Option<Https> {
    let Some(url) = nonos_git::remote_url(s, GIT_DIR, "origin") else {
        let line = format!("{command}: no origin; this repository was not cloned");
        Output::new(&mut state.scrollback).writeln(line.as_bytes());
        return None;
    };
    let Some(remote) = parse_url(&url) else {
        let line = format!("{command}: the origin is not an https url");
        Output::new(&mut state.scrollback).writeln(line.as_bytes());
        return None;
    };
    let transport = Https::new(remote, rtc_now());
    if let Route::Down(why) = transport.route() {
        let line = format!("{command}: {why}, so nothing was asked");
        Output::new(&mut state.scrollback).writeln(line.as_bytes());
        return None;
    }
    Some(transport)
}

/// Report a fetch or pull failure in terms of what the person can do.
pub(super) fn say_fetch_failure(
    state: &mut State,
    command: &str,
    error: FetchError,
    why: Option<&'static str>,
) {
    let mut out = Output::new(&mut state.scrollback);
    let reason: &str = match error {
        FetchError::Transport(e) => {
            say_failure(&mut out, command, e, why);
            return;
        }
        FetchError::NoSuchBranch => "the remote has no branch of that name",
        FetchError::Unsupported => "the remote does not offer what this asks (shallow fetch)",
        FetchError::Incomplete => "the remote sent a pack missing objects; nothing was changed",
        FetchError::Repo(RepoError::NotFastForward) => {
            "the branch has commits the remote does not; merge is not available yet, nothing was changed"
        }
        FetchError::Repo(RepoError::LocalChanges) => {
            "local changes are in the way (staged, edited, or an untracked file); commit or remove them, nothing was changed"
        }
        FetchError::Repo(RepoError::Detached) => "HEAD is not on a branch",
        FetchError::Repo(RepoError::NoHead) => "nothing committed yet",
        FetchError::Repo(_) => "the repository here could not be read or written",
    };
    out.writeln(format!("{command}: {reason}").as_bytes());
}
