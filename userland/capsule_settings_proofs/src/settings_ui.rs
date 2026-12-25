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

//! The panel geometry the hover of the pointer is named by, mounted as the
//! capsule has it: the walk over the rows of a section, the hit tests of the click and
//! the hover built on them.

#[path = "../../capsule_settings/src/settings/ui/bytes.rs"]
pub mod bytes;
#[path = "../../capsule_settings/src/settings/ui/control_geom.rs"]
pub mod control_geom;
#[path = "../../capsule_settings/src/settings/ui/field_note.rs"]
pub mod field_note;
#[path = "../../capsule_settings/src/settings/ui/field_note_system.rs"]
pub mod field_note_system;
#[path = "../../capsule_settings/src/settings/ui/field_note_user.rs"]
pub mod field_note_user;
#[path = "../../capsule_settings/src/settings/ui/hit.rs"]
pub mod hit;
#[path = "../../capsule_settings/src/settings/ui/hover.rs"]
pub mod hover;
#[path = "../../capsule_settings/src/settings/ui/icon_table.rs"]
pub mod icon_table;
#[path = "../../capsule_settings/src/settings/ui/metrics.rs"]
pub mod metrics;
#[path = "../../capsule_settings/src/settings/ui/nav_geom.rs"]
pub mod nav_geom;
#[path = "../../capsule_settings/src/settings/ui/net_lines.rs"]
pub mod net_lines;
#[path = "../../capsule_settings/src/settings/ui/net_signal.rs"]
pub mod net_signal;
#[path = "../../capsule_settings/src/settings/ui/note_wrap.rs"]
pub mod note_wrap;
#[path = "../../capsule_settings/src/settings/ui/results.rs"]
pub mod results;
#[path = "../../capsule_settings/src/settings/ui/results_geom.rs"]
pub mod results_geom;
#[path = "settings_row.rs"]
pub mod row;
#[path = "../../capsule_settings/src/settings/ui/target.rs"]
pub mod target;
// The value buffer is mounted once, under `text`, and named here too.
pub use crate::text::{valbuf, valbuf_text};
#[path = "../../capsule_settings/src/settings/ui/walk.rs"]
pub mod walk;
#[path = "../../capsule_settings/src/settings/ui/walk_height.rs"]
pub mod walk_height;
#[path = "../../capsule_settings/src/settings/ui/walk_list.rs"]
pub mod walk_list;
#[path = "../../capsule_settings/src/settings/ui/walk_metrics.rs"]
pub mod walk_metrics;
