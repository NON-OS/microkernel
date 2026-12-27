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

pub mod about;
// Shared with nsh: these live in nonos_shell and run there as here.
pub use nonos_shell::builtin::{b64, echo, hash, hex, printf, rand, seq};
pub mod attest;
pub mod attest_export;
pub mod audit;
pub mod bench;
pub mod cap_names;
pub mod capsules;
pub mod clear;
pub mod dev;
pub mod direct_gate;
pub mod display;
pub mod exit_check;
pub mod fs;
pub mod git;
pub mod help;
mod help_layout;
pub(crate) mod help_lines;
pub mod help_one;
pub mod help_pages;
mod help_tools;
mod help_unknown;
pub(crate) mod help_usage;
pub mod history_cmd;
pub mod jobs;
pub mod language;
pub mod log;
pub mod log_lines;
pub mod market;
pub mod motd;
pub mod neofetch;
pub mod nox;
pub mod offline_gate;
pub mod offline_probe;
pub mod ping;
pub mod proc_table;
pub mod ps;
pub mod ps_rows;
pub mod qwen;
pub mod receipt;
#[cfg(feature = "scene-direct")]
pub mod scene;
pub mod seq_job;
pub mod service;
pub mod theme;
pub mod tool;
mod tool_busy;
mod tool_list;
pub(crate) mod tool_refused;
pub mod version;
pub mod which;
pub mod whoami;
