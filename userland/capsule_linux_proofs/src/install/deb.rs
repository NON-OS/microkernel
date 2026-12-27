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

//! The pure parts of Debian, included from the capsule.

#[path = "../../../capsule_linux/src/linux/install/deb/ar.rs"]
pub mod ar;

#[path = "../../../capsule_linux/src/linux/install/deb/fields.rs"]
pub mod fields;

#[path = "../../../capsule_linux/src/linux/install/deb/packages.rs"]
pub mod packages;

#[path = "../../../capsule_linux/src/linux/install/deb/release.rs"]
pub mod release;

#[path = "../../../capsule_linux/src/linux/install/deb/release_date.rs"]
pub mod release_date;

#[path = "../../../capsule_linux/src/linux/install/deb/find.rs"]
pub mod find;

#[path = "../../../capsule_linux/src/linux/install/deb/pinned.rs"]
pub mod pinned;

#[path = "../../../capsule_linux/src/linux/install/deb/pools.rs"]
pub mod pools;
