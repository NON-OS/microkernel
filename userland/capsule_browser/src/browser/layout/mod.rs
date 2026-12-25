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

pub mod boxmodel;
mod build;
pub mod doc;
mod emit_pre;
mod emit_text;
mod fade_layers;
pub mod fade_table;
pub mod filter_table;
mod heading_scale;
#[path = "boxmodel/hit_screen.rs"]
pub mod hit_screen;
mod line_height;
mod px_for;
mod span_metrics;
pub mod wrap;

pub use build::build;
pub use px_for::px_for;
