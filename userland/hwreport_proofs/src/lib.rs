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

//! The rules of the hardware report, proven on the host.

#[cfg(test)]
mod acpi_tests;
#[cfg(test)]
mod args_header_tests;
#[cfg(test)]
mod bench_precision_tests;
#[cfg(test)]
mod bios_year_tests;
#[cfg(test)]
mod capsule_tests;
#[cfg(test)]
mod capsule_text_tests;
#[cfg(test)]
mod census_cpu_tests;
#[cfg(test)]
mod census_tests;
#[cfg(test)]
mod cpu_bench_tests;
#[cfg(test)]
mod digest_tests;
#[cfg(test)]
mod driver_log_tests;
#[cfg(test)]
mod driver_tests;
#[cfg(test)]
mod image_tests;
#[cfg(test)]
mod matrix_fixture_tests;
#[cfg(test)]
mod parse_sweep_tests;
#[cfg(test)]
mod parse_tests;
#[cfg(test)]
mod redact_drop_tests;
#[cfg(test)]
mod redact_tests;
#[cfg(test)]
mod rng;
#[cfg(test)]
mod sample;
#[cfg(test)]
mod save_tests;
#[cfg(test)]
mod scrub_run;
#[cfg(test)]
mod seal_tests;
#[cfg(test)]
mod send_tests;
#[cfg(test)]
mod sweep_driver_tests;
#[cfg(test)]
mod sweep_gen;
#[cfg(test)]
mod sweep_tests;
#[cfg(test)]
mod sweep_tpm_gen;
#[cfg(test)]
mod time_tests;
#[cfg(test)]
mod tpm_tests;

/// the pure decisions of capsule_hwreport, mounted from its source as built.
#[cfg(test)]
#[path = "../../capsule_hwreport/src/pure/mod.rs"]
mod pure;
