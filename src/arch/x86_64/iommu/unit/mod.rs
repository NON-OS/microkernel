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

//! VT-d remapping units: register access, probe, bring-up and enabling,
//! the invalidation queue, cache invalidation, fault reporting, coverage,
//! RMRR lookup and the probed unit report.

pub mod access;
pub mod bringup;
pub mod clock;
pub mod coverage;
pub mod enable;
pub mod fault;
pub mod invalidate;
pub mod probe;
pub mod queue;
pub mod report;
pub mod rmrr_of;
