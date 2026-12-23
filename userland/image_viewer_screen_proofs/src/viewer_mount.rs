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

//! The viewer modules, each mounted public by `#[path]` from the capsule,
//! where its mod.rs keeps most private. `tests/screens/census.rs` holds this
//! list to the one in mod.rs.

#[path = "../../capsule_image_viewer/src/viewer/app.rs"]
pub mod app;
#[path = "../../capsule_image_viewer/src/viewer/arg.rs"]
pub mod arg;
#[path = "../../capsule_image_viewer/src/viewer/arg_cadence.rs"]
pub mod arg_cadence;
#[path = "../../capsule_image_viewer/src/viewer/budget.rs"]
pub mod budget;
#[path = "../../capsule_image_viewer/src/viewer/caption.rs"]
pub mod caption;
#[path = "../../capsule_image_viewer/src/viewer/decode.rs"]
pub mod decode;
#[path = "../../capsule_image_viewer/src/viewer/decode_op.rs"]
pub mod decode_op;
#[path = "../../capsule_image_viewer/src/viewer/decode_surface.rs"]
pub mod decode_surface;
#[path = "../../capsule_image_viewer/src/viewer/ext.rs"]
pub mod ext;
#[path = "../../capsule_image_viewer/src/viewer/flip.rs"]
pub mod flip;
#[path = "../../capsule_image_viewer/src/viewer/gallery/mod.rs"]
pub mod gallery;
#[path = "../../capsule_image_viewer/src/viewer/hover.rs"]
pub mod hover;
#[path = "../../capsule_image_viewer/src/viewer/keys.rs"]
pub mod keys;
#[path = "../../capsule_image_viewer/src/viewer/load.rs"]
pub mod load;
#[path = "../../capsule_image_viewer/src/viewer/manifest.rs"]
pub mod manifest;
#[path = "../../capsule_image_viewer/src/viewer/nav.rs"]
pub mod nav;
#[path = "../../capsule_image_viewer/src/viewer/overlay.rs"]
pub mod overlay;
#[path = "../../capsule_image_viewer/src/viewer/pointer.rs"]
pub mod pointer;
#[path = "../../capsule_image_viewer/src/viewer/render.rs"]
pub mod render;
#[path = "../../capsule_image_viewer/src/viewer/rotate.rs"]
pub mod rotate;
#[path = "../../capsule_image_viewer/src/viewer/says.rs"]
pub mod says;
#[path = "../../capsule_image_viewer/src/viewer/scale.rs"]
pub mod scale;
#[path = "../../capsule_image_viewer/src/viewer/state.rs"]
pub mod state;
#[path = "../../capsule_image_viewer/src/viewer/target.rs"]
pub mod target;
#[path = "../../capsule_image_viewer/src/viewer/text.rs"]
pub mod text;
#[path = "../../capsule_image_viewer/src/viewer/tick.rs"]
pub mod tick;
#[path = "../../capsule_image_viewer/src/viewer/viewport.rs"]
pub mod viewport;

pub use app::ViewerApp;
