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

//! The first-boot setup wizard drawn on the host through its own render
//! code: every module of capsule_setup_wizard but its entry point, mounted
//! at the crate root where its files name each other (crate::render,
//! crate::state, ...). The kernel calls are answered by the libc and policy
//! shims of demo_screen_proofs. The frames prove layout and rendering only,
//! never the values shown.

extern crate alloc;

#[path = "../../capsule_setup_wizard/src/apps/mod.rs"]
pub mod apps;
/// The compositor rule the display list is made with (displays.rs).
#[path = "../../compositor/src/setup/canvas_scale.rs"]
pub mod canvas_scale;
#[path = "../../capsule_setup_wizard/src/clients/mod.rs"]
pub mod clients;
#[path = "../../capsule_setup_wizard/src/consent/mod.rs"]
pub mod consent;
#[path = "../../setup_layout_proofs/src/displays.rs"]
pub mod displays;
#[path = "../../capsule_setup_wizard/src/host/mod.rs"]
pub mod host;
#[path = "../../capsule_setup_wizard/src/keep/mod.rs"]
pub mod keep;
#[path = "../../capsule_setup_wizard/src/keyless/mod.rs"]
pub mod keyless;
#[path = "../../capsule_setup_wizard/src/lock/mod.rs"]
pub mod lock;
#[path = "../../capsule_setup_wizard/src/name/mod.rs"]
pub mod name;
#[path = "../../capsule_setup_wizard/src/network/mod.rs"]
pub mod network;
#[path = "../../capsule_setup_wizard/src/protocol.rs"]
pub mod protocol;
#[path = "../../capsule_setup_wizard/src/qwen/mod.rs"]
pub mod qwen;
#[path = "../../capsule_setup_wizard/src/render/mod.rs"]
pub mod render;
#[path = "../../capsule_setup_wizard/src/server/mod.rs"]
pub mod server;
#[path = "../../capsule_setup_wizard/src/setup/mod.rs"]
pub mod setup;
#[path = "../../capsule_setup_wizard/src/state.rs"]
pub mod state;
#[path = "../../capsule_setup_wizard/src/text/mod.rs"]
pub mod text;
