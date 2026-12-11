// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The boot as beats the scene shows. Each real stage of the loader has its
//! own: at the firmware handoff the lights come up as the mark rises into
//! place; each check sends a lamp across its face, swells its inlay and
//! moves the decode front of the cipher field; the confirmation when every
//! check has passed is a longer sweep and a brighter swell. A
//! refusal stops the motion and dims the mark to a calm red.

use crate::look::Look;
use crate::math::{exp, sin, smoothstep};
use crate::solid::Pose;

/// The stage the boot is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beat {
    Firmware,
    Signature,
    Measure,
    Rollback,
    Handoff,
    Verified,
    Refused,
}

/// A moment of the boot: time since the scene began, the beat, time since
/// the beat began, and whether motion is reduced to a still frame.
#[derive(Clone, Copy, Debug)]
pub struct Moment<'a> {
    pub t_ms: u32,
    pub beat: Beat,
    pub since_ms: u32,
    pub reduced: bool,
    /// The bytes being checked, which the cipher field settles into: the
    /// kernel measurement and its signatures, as the loader holds them.
    pub data: &'a [u8],
}

/// What the scene draws at a moment.
pub struct Staging<'a> {
    pub pose: Pose,
    pub look: Look,
    /// How far the studio lights are up, 0 dark to 1: the opening.
    pub lit: f32,
    /// Seconds since the scene began, for what drifts.
    pub t: f32,
    /// How far the decode front of the cipher field has crossed, 0 to 1.
    pub reveal: f32,
    pub data: &'a [u8],
}

impl Staging<'_> {
    /// A point of the mark frame placed in the world as the mark stands.
    pub fn pose_point(&self, p: crate::math::V3) -> crate::math::V3 {
        self.pose.world(p)
    }
}

pub fn stage<'a>(m: &Moment<'a>) -> Staging<'a> {
    let t = m.t_ms as f32 / 1000.0;
    let since = m.since_ms as f32 / 1000.0;
    if m.reduced || m.beat == Beat::Refused {
        let look = if m.beat == Beat::Refused { Look::refused() } else { Look::cyan(0.2) };
        let pose = Pose { yaw: 0.42, pitch: 0.06, assembled: 1.0 };
        let reveal = if m.beat == Beat::Refused { 0.0 } else { 1.0 };
        return Staging { pose, look, lit: 1.0, t: 0.0, reveal, data: m.data };
    }
    let assembled = if m.beat == Beat::Firmware { smoothstep(0.0, 1.6, t) } else { 1.0 };
    let pose =
        Pose { yaw: 0.30 * sin(t * 0.35) + 0.32, pitch: 0.06 + 0.03 * sin(t * 0.27), assembled };
    /* The light swells as a beat begins and settles back. */
    let energy = match m.beat {
        Beat::Firmware => 0.25 * assembled,
        Beat::Verified => 0.35 + 0.65 * exp(-since * 2.2),
        _ => 0.25 + 0.5 * exp(-since * 3.5),
    };
    let lit = if m.beat == Beat::Firmware { smoothstep(0.0, 1.4, t) } else { 1.0 };
    let mut look = Look::cyan(energy);
    /* Every check, and the confirmation, sends a lamp across the face. */
    let sweep_s = if m.beat == Beat::Verified { 1.1 } else { 0.7 };
    if m.beat != Beat::Firmware && since < sweep_s {
        look.sweep = Some(-1.6 + 3.2 * since / sweep_s);
    }
    let reveal = crate::front::reveal(m.beat, since);
    Staging { pose, look, lit, t, reveal, data: m.data }
}
