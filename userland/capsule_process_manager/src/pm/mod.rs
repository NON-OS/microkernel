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

mod app;
mod critical;
mod event;
mod format;
mod format_caps;
mod format_labels;
mod format_mem;
mod format_sys;
mod manifest;
pub mod security;
mod state;
mod ui;

pub use app::ProcessManager;
pub use state::{Filter, Row, State};
/// The Authority screen's layout, for the host check that nothing in it is cut.
pub use ui::matrix_geom::{entry_width, laid, HeadSet, Laid, MATRIX};
