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
//! Following the text size chosen in the policy store: every string this
//! process draws through the readable sizes of the toolkit takes the factor
//! (nonos_toolkit::ttf::text_scale). Read on theme_follow once-a-second
//! check, on the same port, and a change repaints the window.

use nonos_policy_client::get_u8;
use nonos_policy_proto::Field;
use nonos_toolkit::ttf::text_scale::{scale, scale_of, set_steps};

/// Take the FontSize of the store into this process; true when it changed.
pub(super) fn follow(port: u32) -> bool {
    take(get_u8(port, Field::FontSize))
}

/// Take one answer from the store: `None`, a store that did not answer,
/// leaves the size as it is, as does a step the table does not have. True
/// when the size changed.
pub fn take(answer: Option<u8>) -> bool {
    let Some(steps) = answer else { return false };
    let before = scale();
    set_steps(steps);
    scale() != before && scale() == scale_of(steps)
}
