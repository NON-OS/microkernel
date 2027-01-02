// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel Apple silicon modules (AIC, RTKit, SMC, DockChannel HID and
//! others), with the CPU hwcap and SME layout files, mounted by path so the
//! proofs test the source of the kernel.

mod ans;
pub use ans::*;

#[path = "../../../../src/arch/aarch64/apple/aic.rs"]
pub mod aic;
#[path = "../../../../src/arch/aarch64/apple/aic_event.rs"]
pub mod aic_event;
#[path = "../../../../src/arch/aarch64/apple/aic_layout.rs"]
pub mod aic_layout;
#[path = "../../../../src/arch/aarch64/apple/aic_open.rs"]
pub mod aic_open;
#[path = "../../../../src/arch/aarch64/apple/aic_route.rs"]
pub mod aic_route;
#[path = "../../../../src/arch/aarch64/apple/aic_types.rs"]
pub mod aic_types;
#[path = "../../../../src/arch/aarch64/apple/asc_cpu.rs"]
pub mod asc_cpu;
#[path = "../../../../src/arch/aarch64/apple/asc_mailbox.rs"]
pub mod asc_mailbox;
#[path = "../../../../src/arch/aarch64/apple/coproc_memory.rs"]
pub mod coproc_memory;
#[cfg(test)]
#[path = "../../../../src/arch/aarch64/apple/coproc_memory_kernel.rs"]
pub mod coproc_memory_kernel;
#[path = "../../../../src/arch/aarch64/apple/coproc_memory_types.rs"]
pub mod coproc_memory_types;
#[path = "../../../../src/arch/aarch64/apple/dchid_again.rs"]
mod dchid_again;
#[path = "../../../../src/arch/aarch64/apple/dchid_asks.rs"]
pub mod dchid_asks;
#[path = "../../../../src/arch/aarch64/apple/dchid_event.rs"]
pub mod dchid_event;
#[path = "../../../../src/arch/aarch64/apple/dchid_event_blocks.rs"]
mod dchid_event_blocks;
#[path = "../../../../src/arch/aarch64/apple/dchid_frame.rs"]
pub mod dchid_frame;
#[path = "../../../../src/arch/aarch64/apple/dchid_heard.rs"]
pub mod dchid_heard;
#[path = "../../../../src/arch/aarch64/apple/dchid_pad.rs"]
pub mod dchid_pad;
#[path = "../../../../src/arch/aarch64/apple/dchid_pump.rs"]
pub mod dchid_pump;
#[path = "../../../../src/arch/aarch64/apple/dchid_pump_clock.rs"]
mod dchid_pump_clock;
#[path = "../../../../src/arch/aarch64/apple/dchid_pump_route.rs"]
mod dchid_pump_route;
#[path = "../../../../src/arch/aarch64/apple/dchid_pump_take.rs"]
mod dchid_pump_take;
#[path = "../../../../src/arch/aarch64/apple/dchid_start.rs"]
pub mod dchid_start;
#[path = "../../../../src/arch/aarch64/apple/dchid_start_cmd.rs"]
mod dchid_start_cmd;
#[path = "../../../../src/arch/aarch64/apple/dchid_start_types.rs"]
pub mod dchid_start_types;
#[path = "../../../../src/arch/aarch64/apple/dchid_unsent.rs"]
mod dchid_unsent;
#[path = "../../../../src/arch/aarch64/apple/dockchannel.rs"]
pub mod dockchannel;
#[path = "../../../../src/arch/aarch64/apple/fast_ipi.rs"]
pub mod fast_ipi;
#[path = "../../../../src/arch/aarch64/apple/fiq_lost.rs"]
pub mod fiq_lost;
#[path = "../../../../src/arch/aarch64/apple/fiq_sources.rs"]
pub mod fiq_sources;
#[path = "../../../../src/arch/aarch64/apple/firmware_hidf.rs"]
pub mod firmware_hidf;
#[path = "../../../../src/arch/aarch64/apple/firmware_manifest.rs"]
pub mod firmware_manifest;
#[path = "../../../../src/arch/aarch64/apple/firmware_manifest_types.rs"]
pub mod firmware_manifest_types;
#[path = "../../../../src/arch/aarch64/apple/firmware_modules.rs"]
pub mod firmware_modules;
#[path = "../../../../src/arch/aarch64/apple/hid_record.rs"]
pub mod hid_record;
#[path = "../../../../src/arch/aarch64/apple/hid_relay.rs"]
pub mod hid_relay;
#[path = "../../../../src/arch/aarch64/apple/hid_relay_said.rs"]
mod hid_relay_said;
#[path = "../../../../src/arch/aarch64/apple/hid_take.rs"]
pub mod hid_take;
/// Where the kernel keeps the relay, under the path it has there.
pub mod mtp {
    pub use crate::hid_call::lock::{step, RELAY};
}
#[path = "../../../../src/arch/aarch64/cpu/hwcap.rs"]
pub mod hwcap;
#[path = "../../../../src/arch/aarch64/cpu/hwcap_rules.rs"]
mod hwcap_rules;
#[path = "../../../../src/arch/aarch64/apple/mtp_bring_up.rs"]
pub mod mtp_bring_up;
#[path = "../../../../src/arch/aarch64/apple/mtp_hold.rs"]
pub mod mtp_hold;
#[path = "../../../../src/arch/aarch64/apple/mtp_kept.rs"]
pub mod mtp_kept;
#[path = "../../../../src/arch/aarch64/apple/mtp_off.rs"]
pub mod mtp_off;
#[path = "../../../../src/arch/aarch64/apple/mtp_range.rs"]
pub mod mtp_range;
#[path = "../../../../src/arch/aarch64/apple/mtp_sram.rs"]
pub mod mtp_sram;
#[path = "../../../../src/arch/aarch64/apple/mtp_state.rs"]
pub mod mtp_state;
#[path = "../../../../src/arch/aarch64/apple/mtp_state_words.rs"]
pub mod mtp_state_words;
#[cfg(test)]
#[path = "../../../../src/arch/aarch64/apple/mtp_streams.rs"]
pub mod mtp_streams;
#[cfg(test)]
#[path = "../../../../src/arch/aarch64/apple/mtp_why.rs"]
pub mod mtp_why;
#[cfg(test)]
#[path = "../../../../src/kernel_core/init/framebuffer/packing.rs"]
pub mod packing;
#[path = "../../../../src/arch/aarch64/apple/pad_firmware.rs"]
pub mod pad_firmware;
#[path = "../../../../src/arch/aarch64/apple/power_state.rs"]
pub mod power_state;
#[path = "../../../../src/arch/aarch64/apple/rtkit.rs"]
pub mod rtkit;
#[path = "../../../../src/arch/aarch64/apple/rtkit_boot.rs"]
pub mod rtkit_boot;
#[path = "../../../../src/arch/aarch64/apple/rtkit_endpoints.rs"]
pub mod rtkit_endpoints;
#[path = "../../../../src/arch/aarch64/apple/rtkit_out.rs"]
pub mod rtkit_out;
#[path = "../../../../src/arch/aarch64/apple/rtkit_session.rs"]
pub mod rtkit_session;
#[path = "../../../../src/arch/aarch64/apple/rtkit_session_app.rs"]
mod rtkit_session_app;
#[path = "../../../../src/arch/aarch64/apple/rtkit_session_system.rs"]
mod rtkit_session_system;
#[path = "../../../../src/arch/aarch64/apple/rtkit_session_types.rs"]
pub mod rtkit_session_types;
#[path = "../../../../src/arch/aarch64/apple/rtkit_system.rs"]
pub mod rtkit_system;
#[path = "../../../../src/arch/aarch64/apple/sart.rs"]
pub mod sart;
#[path = "../../../../src/arch/aarch64/apple/sart_error.rs"]
mod sart_error;
#[path = "../../../../src/arch/aarch64/apple/sart_layout.rs"]
pub mod sart_layout;
#[path = "../../../../src/arch/aarch64/apple/sart_memory.rs"]
pub mod sart_memory;
#[path = "../../../../src/arch/aarch64/apple/sart_slot.rs"]
mod sart_slot;
#[path = "../../../../src/arch/aarch64/apple/smc.rs"]
pub mod smc;
#[path = "../../../../src/arch/aarch64/apple/smc_battery.rs"]
pub mod smc_battery;
#[path = "../../../../src/arch/aarch64/apple/smc_battery_line.rs"]
pub mod smc_battery_line;
#[path = "../../../../src/arch/aarch64/apple/smc_events.rs"]
pub mod smc_events;
#[path = "../../../../src/arch/aarch64/apple/smc_first_read.rs"]
pub mod smc_first_read;
#[path = "../../../../src/arch/aarch64/apple/smc_heat.rs"]
pub mod smc_heat;
#[path = "../../../../src/arch/aarch64/apple/smc_infos.rs"]
pub mod smc_infos;
#[path = "../../../../src/arch/aarch64/apple/smc_keys.rs"]
pub mod smc_keys;
#[path = "../../../../src/arch/aarch64/apple/smc_lid_button.rs"]
pub mod smc_lid_button;
#[path = "../../../../src/arch/aarch64/apple/smc_link.rs"]
pub mod smc_link;
#[path = "../../../../src/arch/aarch64/apple/smc_link_infos.rs"]
mod smc_link_infos;
#[path = "../../../../src/arch/aarch64/apple/smc_own_memory.rs"]
pub mod smc_own_memory;
#[path = "../../../../src/arch/aarch64/apple/smc_poll.rs"]
pub mod smc_poll;
#[path = "../../../../src/arch/aarch64/apple/smc_power.rs"]
pub mod smc_power;
#[path = "../../../../src/arch/aarch64/apple/smc_power_types.rs"]
pub mod smc_power_types;
#[path = "../../../../src/arch/aarch64/apple/smc_probe.rs"]
pub mod smc_probe;
#[path = "../../../../src/arch/aarch64/apple/smc_region.rs"]
mod smc_region;
#[path = "../../../../src/arch/aarch64/apple/smc_report.rs"]
pub mod smc_report;
#[path = "../../../../src/arch/aarch64/apple/smc_rounds.rs"]
pub mod smc_rounds;
#[path = "../../../../src/arch/aarch64/apple/smc_sram.rs"]
pub mod smc_sram;
#[path = "../../../../src/arch/aarch64/apple/smc_types.rs"]
pub mod smc_types;
#[path = "../../../../src/arch/aarch64/apple/smc_value.rs"]
pub mod smc_value;
#[path = "../../../../src/arch/aarch64/fpu/sme_layout.rs"]
pub mod sme_layout;
#[path = "../../../../src/arch/aarch64/cpu/start_words.rs"]
pub mod start_words;
#[path = "../../../../src/arch/aarch64/apple/wdt.rs"]
pub mod wdt;
