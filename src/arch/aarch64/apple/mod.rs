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

//! Apple silicon: the AIC, the FIQ sources each core has of its own, and
//! the coprocessors' ASC mailbox and RTKit.
//!
//! `aic`, `aic_layout`, `aic_event`, `fast_ipi`, `fiq_sources`,
//! `asc_mailbox` and the `rtkit` files only compute and are tested and
//! fuzzed off the target
//! (userland/apple_proofs); `window`, `asc_window` and `sysregs` are where
//! they meet the machine. The `ans` and `sart` files only compute too, and
//! no window is behind them: nothing here meets the SSD.

pub mod aic;
pub mod aic_event;
pub mod aic_layout;
pub mod aic_open;
pub mod aic_route;
pub mod aic_types;
mod ans_again;
pub mod ans_buffer;
pub mod ans_command;
mod ans_cursor;
pub mod ans_entry;
pub mod ans_live;
pub mod ans_namespace;
pub mod ans_queue;
pub mod ans_queue_types;
pub mod ans_read;
pub mod ans_regs;
pub mod ans_sectors;
pub mod ans_sectors_types;
pub mod ans_send;
pub mod ans_start;
pub mod ans_start_types;
mod ans_step;
pub mod ans_tags;
mod ans_undo;
mod ans_up;
mod ans_up_admin;
pub mod asc_cpu;
pub mod asc_cpu_window;
pub mod asc_mailbox;
pub mod asc_window;
pub mod coproc_memory;
pub mod coproc_memory_kernel;
pub mod coproc_memory_types;
pub mod core_type;
mod dchid_again;
mod dchid_asks;
pub mod dchid_event;
mod dchid_event_blocks;
pub mod dchid_frame;
pub mod dchid_heard;
pub mod dchid_pad;
pub mod dchid_pump;
mod dchid_pump_clock;
mod dchid_pump_route;
mod dchid_pump_take;
pub mod dchid_start;
mod dchid_start_cmd;
pub mod dchid_start_types;
mod dchid_unsent;
pub mod dockchannel;
pub mod dockchannel_window;
pub mod fast_ipi;
pub mod fiq_lost;
pub mod fiq_sources;
pub mod firmware_hidf;
pub mod firmware_manifest;
pub mod firmware_manifest_types;
pub mod firmware_modules;
pub mod hid_record;
pub mod hid_relay;
mod hid_relay_said;
pub mod hid_take;
pub mod mtp;
pub mod mtp_bring_up;
pub mod mtp_hold;
pub mod mtp_kept;
pub mod mtp_off;
pub mod mtp_range;
pub mod mtp_sram;
pub mod mtp_state;
pub mod mtp_state_words;
pub mod mtp_streams;
pub mod mtp_why;
pub mod pad_firmware;
pub mod power_report;
pub mod power_state;
pub mod rtkit;
pub mod rtkit_boot;
pub mod rtkit_endpoints;
pub mod rtkit_out;
pub mod rtkit_session;
pub mod rtkit_session_app;
mod rtkit_session_system;
pub mod rtkit_session_types;
pub mod rtkit_system;
pub mod sart;
mod sart_error;
pub mod sart_layout;
pub mod sart_memory;
mod sart_slot;
pub mod smc;
pub mod smc_battery;
pub mod smc_battery_line;
pub mod smc_events;
pub mod smc_first_read;
pub mod smc_heat;
pub mod smc_infos;
pub mod smc_keys;
pub mod smc_lid_button;
pub mod smc_link;
mod smc_link_infos;
pub mod smc_own_memory;
pub mod smc_poll;
pub mod smc_power;
pub mod smc_power_types;
pub mod smc_probe;
mod smc_region;
pub mod smc_report;
pub mod smc_rounds;
pub mod smc_service;
pub mod smc_shared;
pub mod smc_sram;
pub mod smc_types;
pub mod smc_value;
pub mod smc_window;
pub mod sysregs;
pub mod wdt;
pub mod wdt_window;
pub mod window;
