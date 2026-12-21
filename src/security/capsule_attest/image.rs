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

//! The image a spawn maps and the digest it is checked under: `MeasuredImage`
//! (measured.rs), and with `nonos-staged-load` the digest of an image staged
//! in frames (staging.rs).

mod measured;
#[cfg(feature = "nonos-staged-load")]
mod staging;

pub use measured::MeasuredImage;
#[cfg(feature = "nonos-staged-load")]
pub use staging::Staging;
