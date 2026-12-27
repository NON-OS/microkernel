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

//! The Settings modules, each mounted public by `#[path]` from the capsule,
//! where its mod.rs keeps most private. `tests/screens/census.rs` holds
//! this list to the one in mod.rs.

#[path = "../../../capsule_settings/src/settings/access/mod.rs"]
pub mod access;
#[path = "../../../capsule_settings/src/settings/actions.rs"]
pub mod actions;
#[path = "../../../capsule_settings/src/settings/app.rs"]
pub mod app;
#[path = "../../../capsule_settings/src/settings/app_ready.rs"]
pub mod app_ready;
#[path = "../../../capsule_settings/src/settings/app_tick.rs"]
pub mod app_tick;
#[path = "../../../capsule_settings/src/settings/event/mod.rs"]
pub mod event;
#[path = "../../../capsule_settings/src/settings/ipc/mod.rs"]
pub mod ipc;
#[path = "../../../capsule_settings/src/settings/manifest.rs"]
pub mod manifest;
#[path = "../../../capsule_settings/src/settings/page_tick.rs"]
pub mod page_tick;
#[path = "../../../capsule_settings/src/settings/paint/mod.rs"]
pub mod paint;
#[path = "../../../capsule_settings/src/settings/qwen_tier/mod.rs"]
pub mod qwen_tier;
#[path = "../../../capsule_settings/src/settings/ready_rule.rs"]
pub mod ready_rule;
#[path = "../../../capsule_settings/src/settings/schema/mod.rs"]
pub mod schema;
#[path = "../../../capsule_settings/src/settings/screens/mod.rs"]
pub mod screens;
#[path = "../../../capsule_settings/src/settings/section.rs"]
pub mod section;
#[path = "../../../capsule_settings/src/settings/section_text.rs"]
pub mod section_text;
#[path = "../../../capsule_settings/src/settings/state/mod.rs"]
pub mod state;
#[path = "../../../capsule_settings/src/settings/tick_view.rs"]
pub mod tick_view;
#[path = "../../../capsule_settings/src/settings/ui/mod.rs"]
pub mod ui;

pub use app_ready::Settings;
