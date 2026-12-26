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

//! Batteries and AC adapters, and a laptop's battery path whole: its tables
//! through the interpreter, capsule_acpi's fold into the kernel's word, the
//! kernel's report, and the bar's and About's words, each mounted by path.

#[path = "../../../../capsule_about/src/about/data/battery.rs"]
mod about_battery;
mod bare_machine_tests;
#[path = "../../../../capsule_desktop_shell/src/state/indicators/battery_text/mod.rs"]
pub mod battery_text;
mod charger_tests;
mod declared_tests;
mod dying_tests;
mod endless_tests;
mod full_tests;
#[path = "../../../../capsule_acpi/src/power/heat.rs"]
mod heat;
mod heat_tests;
#[path = "../../../../capsule_desktop_shell/src/state/indicators/heat_text.rs"]
pub mod heat_text;
mod impossible_tests;
mod impossible_word_tests;
mod info_tests;
mod laptop;
mod laptop_read;
mod laptop_regs;
mod laptop_tests;
mod laptop_two;
mod minutes_tests;
#[path = "../../../../../src/hardware/broker/acpi/power_report.rs"]
mod power_report;
mod presence_tests;
mod psr_tests;
mod qemu_battery_tests;
mod race;
#[path = "../../../../capsule_acpi/src/power/read.rs"]
mod read;
mod readings_fuzz_tests;
mod refusal_tests;
mod report_tests;
#[path = "../../../../capsule_acpi/src/power/retry.rs"]
mod retry;
mod retry_tests;
#[path = "../../../../capsule_settings/src/settings/state/power.rs"]
pub mod settings_power;
#[path = "../../../../capsule_acpi/src/power/state.rs"]
pub mod state;
mod status_tests;
#[path = "../../../../capsule_acpi/src/power/steady.rs"]
mod steady;
mod steady_tests;
mod string_hid_tests;
mod two_battery_tests;
#[path = "../../../../capsule_acpi/src/power/word.rs"]
mod word;
