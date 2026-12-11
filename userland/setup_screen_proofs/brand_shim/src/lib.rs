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

//! The brand crate of the installer and setup, its own files mounted.

#![no_std]

extern crate alloc;

#[path = "../../../capsule_install/brand/src/faces.rs"]
mod faces;
#[path = "../../../capsule_install/brand/src/frame.rs"]
mod frame;
#[path = "../../../capsule_install/brand/src/labels.rs"]
mod labels;
#[path = "../../../capsule_install/brand/src/mark.rs"]
mod mark;
#[path = "../../../capsule_install/brand/src/palette.rs"]
pub mod palette;
#[path = "../../../capsule_install/brand/src/pixels.rs"]
mod pixels;
#[path = "../../../capsule_install/brand/src/release.rs"]
mod release;
#[path = "../../../capsule_install/brand/src/scale.rs"]
pub mod scale;
#[path = "../../../capsule_install/brand/src/type_set.rs"]
mod type_set;

pub use faces::Face;
pub use frame::emblem;
pub use labels::{label, label_w, marker};
pub use mark::mark;
pub use release::release;
pub use type_set::{line_h, measure, text};
