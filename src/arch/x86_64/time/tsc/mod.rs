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

//! The x86_64 TSC driver: feature detection, calibration, unit
//! conversion, delays, elapsed time, per-CPU offsets and statistics,
//! with its public API re-exported here.

pub mod asm;
pub mod calibration;
pub mod constants;
mod conversion;
pub mod cpuid_ops;
mod delay;
mod elapsed;
mod error;
mod features;
pub mod globals;
mod init_state;
pub mod io;
mod per_cpu;
mod rdtsc;
pub mod state;
mod stats_query;
pub mod types;

pub use asm::{rdtsc, rdtsc_unserialized, rdtscp, read_tsc};
pub use calibration::cpuid::get_cpuid_frequency;
pub use calibration::hpet::calibrate_with_hpet;
pub use calibration::pit::calibrate_with_pit;
pub use calibration::{calibrate, calibrate_with_hpet_base, set_frequency};
pub use constants::{
    CALIBRATION_SAMPLES, DEFAULT_CALIBRATION_MS, MAX_CPUS, MAX_FREQUENCY, MIN_FREQUENCY,
};
pub use conversion::{
    ms_to_ticks, ns_to_ticks, ns_to_tsc, ticks_to_ms, ticks_to_ns, ticks_to_us, us_to_ticks,
};
pub use cpuid_ops::{cpuid, cpuid_max_extended_leaf, cpuid_max_leaf};
pub use delay::{delay_ms, delay_ns, delay_precise_ns, delay_us};
pub use elapsed::{elapsed_ms, elapsed_ns};
pub use error::{TscError, TscResult};
pub use features::{detect_features, is_invariant};
pub use globals::{
    CALIBRATED, CALIBRATION, FEATURES, INITIALIZED, PER_CPU_TSC, STATS_RDTSCP_CALLS,
    STATS_RDTSC_CALLS,
};
pub use io::{inb, outb};
pub use per_cpu::init_cpu;
pub use state::{get_statistics, init, init_with_hpet, is_initialized};
pub use types::{CalibrationSource, PerCpuTsc, TscCalibration, TscFeatures, TscStatistics};
