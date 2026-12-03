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

//! The peer list of a program this machine built (security::local_build),
//! applied to the calling process: LOCAL_PEERS, by the mark its admission
//! set, whatever it is named (peers_check.rs).

use super::super::peers::{peers_of, LOCAL_PEERS};
use super::{caller_group, caller_name};

/// The list the calling process is held to, or None when it is held to
/// none. A program this machine built is held to LOCAL_PEERS by the mark its
/// admission set, whatever it is named; any other process by its name.
pub(crate) fn caller_peers() -> Option<&'static [&'static str]> {
    let group = caller_group()?;
    if crate::process::is_local_build(group) {
        return Some(LOCAL_PEERS);
    }
    caller_name().and_then(|name| peers_of(&name))
}

/// Whether the caller is a program this machine built and `target` is not
/// on its list: then no other rule is asked.
pub(super) fn held_from(target: &str) -> bool {
    caller_group().is_some_and(crate::process::is_local_build) && !LOCAL_PEERS.contains(&target)
}
