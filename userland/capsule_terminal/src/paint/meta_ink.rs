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
//! The ink of the duration beside a command block.
//!
//! The stripe says how the command ended, and a finished command's duration
//! takes the same ink. `run` is a quiet tone chosen for a mark, not for text:
//! on the block tints it falls under the body floor on the dark and light
//! grounds, so a command still running gives its duration the theme's `dim`,
//! which clears it on every profile (terminal_host_proofs theme_host).

/// The ink for the duration of a command whose stripe is `stripe`.
pub fn duration_ink(stripe: u32, running: bool, dim: u32) -> u32 {
    if running {
        dim
    } else {
        stripe
    }
}
