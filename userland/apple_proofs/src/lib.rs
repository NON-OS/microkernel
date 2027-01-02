// NONOS Operating System (AGPL-3.0-or-later)
//! Host tests for src/arch/aarch64/apple, mounted by #[path].

extern crate alloc;

pub mod apple;
pub mod dart;
pub mod hardware;

// The interrupt broker of the kernel over a model AIC, at the paths its files name.
#[cfg(test)]
pub mod arch;
// The memory of a coprocessor over the IOMMU contract of the kernel.
#[cfg(test)]
pub mod dma_bench;
#[cfg(test)]
mod dma_frames_tests;
#[cfg(test)]
mod dma_run_tests;
#[cfg(test)]
mod dma_wide_tests;
pub mod hid_call;
#[cfg(test)]
pub mod irq_bench;
#[cfg(test)]
pub mod irq_bench_chip;
#[cfg(test)]
mod irq_broker_gic_tests;
#[cfg(test)]
mod irq_broker_tests;
/// The log of the kernel, which a failed drop writes to.
#[cfg(test)]
pub mod log {
    macro_rules! line {
        ($($what:tt)*) => { eprintln!($($what)*) };
    }
    pub(crate) use line as warn;
}
#[cfg(test)]
pub mod memory;
#[cfg(test)]
mod power_state_tests;
#[cfg(test)]
pub mod process;
#[cfg(test)]
pub mod sys;
/// What MkAppleHidRead names from the root of the kernel.
#[cfg(not(test))]
pub mod arch {
    pub use crate::apple::hid_take::{open as apple_hid_open, take as apple_hid_take};
}
pub mod services {
    pub mod registry {
        pub use crate::hid_call::user::{caller_owns, lookup_service};
    }
}
pub mod syscall {
    pub mod microkernel {
        pub use crate::hid_call::{apple_hid_read, errnos};
    }
}
pub mod usercopy {
    pub use crate::hid_call::user::{validate_user_write, write_user_bytes};
}

#[cfg(test)]
mod aic_layout_tests;
#[cfg(test)]
mod aic_line_tests;
#[cfg(test)]
mod aic_model;
#[cfg(test)]
mod aic_model_regs;
#[cfg(test)]
mod aic_route_tests;
#[cfg(test)]
mod aic_tests;
#[cfg(test)]
mod ans_again_tests;
#[cfg(test)]
mod ans_down_tests;
#[cfg(test)]
mod ans_edge_tests;
#[cfg(test)]
mod ans_entry_tests;
#[cfg(test)]
mod ans_kept_tests;
#[cfg(test)]
mod ans_model;
#[cfg(test)]
mod ans_model_iop;
#[cfg(test)]
mod ans_model_port;
#[cfg(test)]
mod ans_model_run;
#[cfg(test)]
mod ans_queue_tests;
#[cfg(test)]
mod ans_read_tests;
#[cfg(test)]
mod ans_ring_tests;
#[cfg(test)]
mod ans_sart_tests;
#[cfg(test)]
mod ans_sectors_fault_tests;
#[cfg(kani)]
mod ans_sectors_kani;
#[cfg(test)]
mod ans_sectors_tests;
#[cfg(test)]
mod ans_start_tests;
#[cfg(test)]
mod ans_stop_tests;
#[cfg(test)]
mod ans_wait_tests;
#[cfg(test)]
mod asc_cpu_tests;
#[cfg(test)]
mod asc_mailbox_tests;
/// How the desktop bar reads the battery word.
#[cfg(test)]
#[path = "../../capsule_desktop_shell/src/state/indicators/battery_text/reading.rs"]
pub mod battery_reading;
#[cfg(test)]
mod coproc_memory_tests;
#[cfg(test)]
mod dart_again_tests;
#[cfg(test)]
mod dart_left_reset_tests;
#[cfg(test)]
mod dart_left_tests;
#[cfg(test)]
mod dart_page_tests;
#[cfg(test)]
mod dart_pair_tests;
#[cfg(test)]
mod dart_range_tests;
#[cfg(test)]
mod dart_refused_tests;
#[cfg(test)]
mod dart_set_tests;
#[cfg(test)]
mod dart_stuck_tests;
#[cfg(test)]
mod dart_table_tests;
#[cfg(test)]
mod dart_tests;
#[cfg(test)]
mod dart_unit_flush_tests;
#[cfg(test)]
mod dart_unit_model;
#[cfg(test)]
mod dart_unit_tests;
#[cfg(test)]
mod dart_wide_tests;
#[cfg(test)]
mod dchid_again_tests;
#[cfg(test)]
mod dchid_asks_tests;
#[cfg(test)]
mod dchid_event_tests;
#[cfg(test)]
mod dchid_frame_tests;
#[cfg(test)]
mod dchid_heard_tests;
#[cfg(test)]
mod dchid_keyboard_again_tests;
#[cfg(test)]
mod dchid_no_stm_tests;
#[cfg(test)]
mod dchid_pad_tests;
#[cfg(test)]
mod dchid_pump_dead_tests;
#[cfg(test)]
mod dchid_pump_tests;
#[cfg(test)]
mod dchid_send_tests;
#[cfg(test)]
mod dchid_start_tests;
#[cfg(test)]
mod dchid_unsent_tests;
#[cfg(test)]
mod dockchannel_tests;
#[cfg(test)]
mod fiq_lost_tests;
#[cfg(test)]
mod fiq_sources_tests;
#[cfg(test)]
mod firmware_tests;
#[cfg(test)]
mod hid_relay_full_tests;
#[cfg(test)]
mod hid_relay_tests;
#[cfg(test)]
mod hwcap_tests;
#[cfg(test)]
mod mtp_bring_up_tests;
#[cfg(test)]
mod mtp_fault_tests;
#[cfg(test)]
mod mtp_kept_tests;
#[cfg(test)]
mod mtp_late_tests;
#[cfg(test)]
mod mtp_limits_tests;
#[cfg(test)]
mod mtp_model;
#[cfg(test)]
mod mtp_model_fifo;
#[cfg(test)]
mod mtp_range_tests;
#[cfg(test)]
mod mtp_sram_tests;
#[cfg(test)]
mod mtp_state_tests;
#[cfg(test)]
mod mtp_streams_tests;
#[cfg(test)]
mod mtp_transport_tests;
#[cfg(test)]
mod mtp_why_tests;
#[cfg(test)]
mod packing_tests;
#[cfg(test)]
mod pad_firmware_tests;
#[cfg(test)]
mod register_number_tests;
#[cfg(test)]
mod rtkit_boot_tests;
#[cfg(test)]
mod rtkit_oslog_tests;
#[cfg(test)]
mod rtkit_session_app_tests;
#[cfg(test)]
mod rtkit_session_tests;
#[cfg(test)]
mod rtkit_tests;
#[cfg(test)]
mod sart_edge_tests;
#[cfg(test)]
mod sart_fault_tests;
#[cfg(test)]
mod sart_model;
#[cfg(test)]
mod sart_tests;
#[cfg(test)]
mod smc_battery_line_tests;
#[cfg(test)]
mod smc_battery_tests;
#[cfg(test)]
mod smc_events_tests;
#[cfg(test)]
mod smc_heat_tests;
#[cfg(test)]
mod smc_infos_tests;
#[cfg(test)]
mod smc_inline_tests;
#[cfg(test)]
mod smc_link_model;
#[cfg(test)]
mod smc_link_tests;
#[cfg(test)]
mod smc_model;
#[cfg(test)]
mod smc_poll_tests;
#[cfg(test)]
mod smc_power_tests;
#[cfg(test)]
mod smc_probe_tests;
#[cfg(test)]
mod smc_report_tests;
#[cfg(test)]
mod smc_rounds_tests;
#[cfg(test)]
mod smc_tests;
#[cfg(test)]
mod sme_layout_tests;
#[cfg(test)]
mod start_words_tests;
#[cfg(test)]
mod wdt_tests;
