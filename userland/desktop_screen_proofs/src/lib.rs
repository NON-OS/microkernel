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

//! The desktop shell as demo_screen_proofs mounts it, named again here so the
//! desktop frames are drawn by the same mount, its shims and its build script,
//! and no second copy of the shell can drift from the first.

pub use demo_screen_proofs::desk;
pub use demo_screen_proofs::render;
pub use demo_screen_proofs::server;
pub use demo_screen_proofs::state;
pub use demo_screen_proofs::vfs_client;

/// How many apps of the shell's table a scene opens windows for: the
/// seventeen the goldens were drawn with. A row the table gains (the clock's
/// Launchpad tile) leaves every scene, and so every golden, as it was.
pub const SCENE_APPS: usize = 17;
