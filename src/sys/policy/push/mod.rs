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

//! Typed policy pushes: `push_bool`, `push_i8` and `push_string`, with
//! `PolicyPushError`.

pub mod error;
pub mod push_bool;
pub mod push_i8;
pub mod push_string;

pub use error::PolicyPushError;
pub use push_bool::push_bool;
pub use push_i8::push_i8;
pub use push_string::push_string;
