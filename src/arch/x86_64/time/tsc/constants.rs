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

//! TSC limits: `MAX_CPUS`, calibration interval and sample count, and
//! the accepted frequency range `MIN_FREQUENCY` to `MAX_FREQUENCY`.

pub const MAX_CPUS: usize = 256;

pub const DEFAULT_CALIBRATION_MS: u32 = 50;

pub const CALIBRATION_SAMPLES: usize = 5;

pub const MIN_FREQUENCY: u64 = 100_000_000;

pub const MAX_FREQUENCY: u64 = 10_000_000_000;
