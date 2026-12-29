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

//! Host proofs for the window manager's geometry. The `#[path]` includes pull
//! in the real production source so the tests pin the shipping hit-testing and
//! clamping used by click-to-raise and window placement.

extern crate alloc;

// The geometry module includes rect and constrain once; the tests reach them
// at the crate root through these names.
pub use geometry::{constrain, rect};

// The stack, the hit test and click to focus, under the `crate::` paths their
// files name each other by: geometry, window, z_order and focus.
#[path = "../../capsule_wm/src/geometry/mod.rs"]
pub mod geometry;

pub mod window;

#[path = "../../capsule_wm/src/z_order/mod.rs"]
pub mod z_order;

// The tiling layout (letter gpu 09, step 1), not yet in the capsule.
#[path = "../../capsule_wm/src/focus/mod.rs"]
pub mod focus;
/// Not in the capsule's tree yet: the server wires it (focus/hang.rs).
#[path = "../../capsule_wm/src/focus/hang.rs"]
pub mod hang;
#[path = "../../capsule_wm/src/tile/mod.rs"]
pub mod tile;

// The wire every request arrives on: the header decode the loop runs before
// dispatch, and the encoders a refusal is answered with.
#[path = "../../capsule_wm/src/protocol/mod.rs"]
pub mod protocol;

// The request handlers that read a body without a kernel call.
pub mod server;

// Whether the compositor is owed the stack again after a lost focus_set.
#[path = "../../capsule_wm/src/state/restack.rs"]
pub mod restack;

// The band at the foot of the screen the shell keeps for its dock, if any.
#[path = "../../capsule_wm/src/state/bottom_band.rs"]
pub mod bottom_band;

#[cfg(test)]
mod bottom_band_tests;

#[cfg(test)]
mod tests;
