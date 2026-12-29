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

//! The window's paint, each file mounted public from capsule_simplex_ui/ui,
//! whose mod.rs keeps them private. `tests/screens/census.rs` holds this
//! list to the one in that mod.rs, less the modules that call other programs.

#[path = "../../capsule_simplex_ui/src/ui/badge.rs"]
pub mod badge;
#[path = "../../capsule_simplex_ui/src/ui/bubble.rs"]
pub mod bubble;
#[path = "../../capsule_simplex_ui/src/ui/bubble_draw.rs"]
pub mod bubble_draw;
#[path = "../../capsule_simplex_ui/src/ui/fit.rs"]
pub mod fit;
#[path = "../../capsule_simplex_ui/src/ui/hit.rs"]
pub mod hit;
#[path = "../../capsule_simplex_ui/src/ui/manifest.rs"]
pub mod manifest;
#[path = "../../capsule_simplex_ui/src/ui/metrics.rs"]
pub mod metrics;
#[path = "../../capsule_simplex_ui/src/ui/paint.rs"]
pub mod paint;
#[path = "../../capsule_simplex_ui/src/ui/paint_chat.rs"]
pub mod paint_chat;
#[path = "../../capsule_simplex_ui/src/ui/paint_connect.rs"]
pub mod paint_connect;
#[path = "../../capsule_simplex_ui/src/ui/paint_core.rs"]
pub mod paint_core;
#[path = "../../capsule_simplex_ui/src/ui/paint_field.rs"]
pub mod paint_field;
#[path = "../../capsule_simplex_ui/src/ui/paint_header.rs"]
pub mod paint_header;
#[path = "../../capsule_simplex_ui/src/ui/paint_list.rs"]
pub mod paint_list;
#[path = "../../capsule_simplex_ui/src/ui/paint_name.rs"]
pub mod paint_name;
#[path = "../../capsule_simplex_ui/src/ui/paint_panel.rs"]
pub mod paint_panel;
#[path = "../../capsule_simplex_ui/src/ui/paint_row.rs"]
pub mod paint_row;
#[path = "../../capsule_simplex_ui/src/ui/sheet.rs"]
pub mod sheet;
#[path = "../../capsule_simplex_ui/src/ui/theme.rs"]
pub mod theme;
#[path = "../../capsule_simplex_ui/src/ui/view.rs"]
pub mod view;
