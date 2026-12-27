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

//! When the shell makes its links with a peer afresh. The input router and the
//! compositor keep what the shell gave them (its input subscription and grab,
//! its overlays) in memory only, so one that init started again holds none of
//! it: the shell compares the pid the registry names with the pid its link was
//! made with (wm_follow_rule.rs) and makes the link again. The new pid is held
//! only once the link with it is made, so a link that fails is tried again.

use super::wm_follow_rule::lost;

/// What a tick does about the compositor named now (`registered`) given the
/// one the overlays are held with (`held`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compositor {
    /// None was named at start: the overlays are with this one.
    Adopt,
    /// The same one, or none named just now: nothing to do.
    Keep,
    /// Another one: the overlays are registered with it again.
    Remake,
}

pub fn compositor_step(held: u32, registered: u32) -> Compositor {
    if held == 0 {
        Compositor::Adopt
    } else if lost(held, registered) {
        Compositor::Remake
    } else {
        Compositor::Keep
    }
}

/// Whether the input subscription and grab are gone with the router they
/// were made with: one is held, and the registry names another router.
pub fn input_lost(ready: bool, subscribed: u32, registered: u32) -> bool {
    ready && lost(subscribed, registered)
}

/// The pid the overlays are held with after trying to register them with
/// `registered`: that pid once `made`, else still `held`.
pub fn held_after(held: u32, registered: u32, made: bool) -> u32 {
    if made {
        registered
    } else {
        held
    }
}
