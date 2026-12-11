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

//! NØNOS motion. Anything arriving settles: a cubic ease-out with no
//! overshoot. Anything leaving goes on the mirror ease-in. Progress is in
//! 1024ths, as the toolkit animations count it, so the loader, setup and the
//! desktop move on one curve.

/// Progress units in a whole: 1024 is done.
pub const ONE: u32 = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    Linear,
    /// Cubic ease-out: fast start, a soft landing.
    Settle,
    /// Cubic ease-in: a soft start, gone at full speed.
    Leave,
}

/// The eased value of progress `t` (0 to `ONE`) on `curve`.
pub fn ease(curve: Curve, t: u32) -> u32 {
    let t = t.min(ONE) as u64;
    let u = ONE as u64;
    match curve {
        Curve::Linear => t as u32,
        Curve::Settle => {
            let d = u - t;
            (u - d * d * d / (u * u)) as u32
        }
        Curve::Leave => (t * t * t / (u * u)) as u32,
    }
}

/// Progress `elapsed_ms` into a motion of `duration_ms`, in 1024ths.
pub fn progress(elapsed_ms: u32, duration_ms: u32) -> u32 {
    if duration_ms == 0 {
        return ONE;
    }
    (elapsed_ms.min(duration_ms) as u64 * ONE as u64 / duration_ms as u64) as u32
}

/// A step between screens of setup: a page arrives.
pub const STEP_MS: u32 = 200;
/// A control answering a key: a selection moves.
pub const QUICK_MS: u32 = 150;
/// A screen leaving or a panel opening.
pub const PANEL_MS: u32 = 250;
/// The confirmation once every check has passed.
pub const CONFIRM_MS: u32 = 400;
