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

//! The decode front of the cipher field: where it stands as each beat
//! begins, and how it moves on from the beat before.

use crate::beat::Beat;
use crate::math::{mix, smoothstep};

/// Where the decode front stands when each beat begins: it crosses with
/// the checks.
pub fn front(beat: Beat) -> f32 {
    match beat {
        Beat::Firmware | Beat::Refused => 0.0,
        Beat::Signature => 0.25,
        Beat::Measure => 0.5,
        Beat::Rollback => 0.72,
        Beat::Handoff => 0.9,
        Beat::Verified => 1.0,
    }
}

/// The beat before `beat`, whose front this one moves on from.
fn before(beat: Beat) -> Beat {
    match beat {
        Beat::Signature => Beat::Firmware,
        Beat::Measure => Beat::Signature,
        Beat::Rollback => Beat::Measure,
        Beat::Handoff => Beat::Rollback,
        Beat::Verified => Beat::Handoff,
        other => other,
    }
}

/// How far the front has crossed `since` seconds into `beat`.
pub fn reveal(beat: Beat, since: f32) -> f32 {
    mix(front(before(beat)), front(beat), smoothstep(0.0, 0.7, since))
}
