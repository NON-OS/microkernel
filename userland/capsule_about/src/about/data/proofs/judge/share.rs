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

//! How much of the mark over the board is filled: one part for each step the
//! title is about, clockwise from the top. The proven parts come first, the
//! failed ones after them, and the rest stays dark.

use super::state::State;
use super::step::Step;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Share {
    pub proven: u32,
    pub failed: u32,
    pub of: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Proven,
    Failed,
    Dark,
}

impl Share {
    pub fn of(steps: &[&Step]) -> Self {
        let count = |state| steps.iter().filter(|s| s.state == state).count() as u32;
        Share { proven: count(State::Proven), failed: count(State::Failed), of: steps.len() as u32 }
    }

    /// The part of the mark a point lies in, `x` to the right of its centre
    /// and `y` below it.
    pub fn part(&self, x: i32, y: i32) -> Part {
        if within(x, y, self.proven, self.of) {
            Part::Proven
        } else if within(x, y, self.proven + self.failed, self.of) {
            Part::Failed
        } else {
            Part::Dark
        }
    }
}

/// Whether a point lies in the first `num` of `den` parts of a turn from
/// twelve o'clock. Each quarter is turned onto the first, where the slope
/// orders the angles as the ring of the toolkit has it.
fn within(x: i32, y: i32, num: u32, den: u32) -> bool {
    if num >= den {
        return den != 0;
    }
    let (x, y) = (i64::from(x), i64::from(y));
    let (quarter, u, v) = if x >= 0 && y < 0 {
        (0, x, -y)
    } else if x > 0 {
        (1, y, x)
    } else if y > 0 {
        (2, -x, y)
    } else {
        (3, -y, -x)
    };
    let (last, rest) = (num * 4 / den, i64::from(num * 4 % den));
    quarter < last || quarter == last && u * (i64::from(den) - rest) < v * rest
}
