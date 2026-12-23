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

//! One file per screen. Each paints the content column and reaches nothing
//! outside it.

pub mod confirm;
mod confirm_fate;
mod confirm_plan;
pub mod confirm_word;
mod disk_rows;
pub mod disks;
pub mod done;
pub mod failed;
pub mod failed_advice;
mod failed_request;
pub mod failed_text;
pub mod owner;
pub mod proofs;
mod reason;
mod section;
pub mod welcome;
mod welcome_prepare;
pub mod writing;
