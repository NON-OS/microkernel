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

//! The workbench a new process belongs to.
//!
//! A label is set once, at spawn, and never changes. A child of a member is a
//! member of the same workbench whatever it asks; a spawn a broker makes on
//! someone's behalf belongs to both, and is refused when they name two
//! different workbenches; only the trusted-band shell may place an unlabelled
//! child into a workbench. `formal/Formal/Workbench.lean` (`spawnLabel`,
//! `unionLabel`, `childLabel`) states this function; the refinement lemma ties
//! the extracted code to it.

/// What a spawn's label comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnLabel {
    /// The caller and the beneficiary are members of different workbenches.
    Refused,
    /// Neither is a member, and no launch was honoured.
    Unlabelled,
    /// A member of this workbench.
    Member(u64),
}

/// The label of a process `caller` spawns on behalf of `behalf` (the caller
/// itself when there is no beneficiary). `launch` is the workbench the shell
/// asked to start the child in; it counts only when `by_shell`, which the
/// kernel reads from the caller's verified role and never from an argument.
pub fn spawn_label(
    caller: Option<u64>,
    behalf: Option<u64>,
    launch: Option<u64>,
    by_shell: bool,
) -> SpawnLabel {
    match (caller, behalf) {
        (Some(a), Some(b)) => {
            if a == b {
                SpawnLabel::Member(a)
            } else {
                SpawnLabel::Refused
            }
        }
        (Some(a), None) => SpawnLabel::Member(a),
        (None, Some(b)) => SpawnLabel::Member(b),
        (None, None) => match launch {
            Some(w) => {
                if by_shell {
                    SpawnLabel::Member(w)
                } else {
                    SpawnLabel::Unlabelled
                }
            }
            None => SpawnLabel::Unlabelled,
        },
    }
}
