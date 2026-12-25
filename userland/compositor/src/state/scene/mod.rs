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

mod drop_band;
mod drop_by_pid;
mod drop_layer;
mod drop_surface;
mod layer;
mod layers;
mod look;
mod new;
mod raise;
mod reap_unattachable;
mod refused;
mod set_content;
mod set_cursor;
mod set_opaque;
mod snapshot;
mod submit;
mod submit_keyed;
mod table;
pub mod watch;

pub use layer::{Content, Layer, MAX_LAYERS_PER_OWNER};
pub use refused::Refused;
pub use table::SceneTable;
pub use watch::{Watch, BLANK, FLOOD, HUGE};
