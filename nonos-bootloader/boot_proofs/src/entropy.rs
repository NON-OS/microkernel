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

//! The seed of the kernel and the last step of its collection, the real files.

#[path = "../../src/entropy/seed.rs"]
pub mod seed;
#[path = "../../src/entropy/squeeze.rs"]
pub mod squeeze;
#[path = "../../src/entropy/types.rs"]
pub mod types;
#[path = "../../src/entropy/util.rs"]
pub mod util;
