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

//! Who may start a release built on another machine, and with what: the
//! release form of MkProcSpawn (rules.rs). Its trailer folds to a release
//! root a person enrolled (security::dev_roots), which pins the caps the app
//! was built for; the child holds those and nothing past them.

use super::admit::{Refusal, LOCAL_CEILING, PROCESS_SPAWN};

/// The caps a release child starts with, or why it may not start.
///
/// `pinned` is the caps of the enrolled release root the trailer folds to
/// at the app slot, with `requested` and the measured image; None when it
/// folds to none, opens another slot or does not fold, one refusal for all,
/// so a caller learns nothing of which roots are enrolled. `requested` must
/// be the pinned caps exactly: a cap more or less folds to another root.
/// What a person granted the image at the console (`granted`) is added, and
/// the sum is held to the pinned caps inside `LOCAL_CEILING` and to the
/// caps of the caller.
pub fn release_admit(
    pinned: Option<u64>,
    requested: u64,
    granted: u64,
    caller_caps: u64,
) -> Result<u64, Refusal> {
    let Some(pinned) = pinned else {
        return Err(Refusal::NotLocalBuild);
    };
    if requested != pinned {
        return Err(Refusal::NotLocalBuild);
    }
    if caller_caps & PROCESS_SPAWN == 0 {
        return Err(Refusal::NoProcessSpawn);
    }
    let asked = requested | granted;
    if asked & !(pinned & LOCAL_CEILING) != 0 {
        return Err(Refusal::BeyondCeiling);
    }
    if asked & !caller_caps != 0 {
        return Err(Refusal::BeyondCaller);
    }
    Ok(asked)
}
