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

//! Re-exports the globals of the TSC driver, init entry points and statistics
//! queries as one state surface.

pub use super::globals::{
    CALIBRATED, CALIBRATION, FEATURES, PER_CPU_TSC, STATS_RDTSCP_CALLS, STATS_RDTSC_CALLS,
};
pub use super::init_state::{init, init_with_hpet, is_initialized};
pub use super::stats_query::{
    get_calibration_source, get_confidence, get_statistics, is_calibrated,
};
