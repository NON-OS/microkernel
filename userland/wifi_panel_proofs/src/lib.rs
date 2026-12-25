// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the WiFi settings panel's client side: the scan wire, the
//! client's join and link messages and its saved network list (with the flags
//! that keep a WPA3 network off WPA2), included through #[path] and driven
//! without a device or a renderer.

extern crate alloc;

#[cfg(test)]
#[path = "../../nonos_wifi_core_proofs/src/fuzz_mut.rs"]
mod fuzz_mut;
#[cfg(test)]
mod scan_fuzz_tests;
#[cfg(test)]
mod shown_tests;
pub mod wifi;

// The saved list names these at the crate root, as in the client crate.
pub use wifi::{join_wire, network};
#[path = "../../nonos_wifi_client/src/driver/ap_words.rs"]
pub mod ap_words;
#[cfg(test)]
mod ap_words_tests;
#[path = "../../nonos_wifi_client/src/driver/firmware_switch.rs"]
pub mod firmware_switch;
#[cfg(test)]
mod firmware_switch_tests;
#[path = "../../nonos_wifi_client/src/driver/fw_step.rs"]
pub mod fw_step;
#[cfg(test)]
mod fw_step_tests;
#[path = "../../nonos_wifi_client/src/driver/intel_step.rs"]
pub mod intel_step;
#[cfg(test)]
mod intel_stop_tests;
#[path = "../../nonos_wifi_client/src/driver/reply.rs"]
pub mod reply;
#[cfg(test)]
mod reply_tests;
#[path = "../../nonos_wifi_client/src/driver/rf_kill.rs"]
pub mod rf_kill;
#[cfg(test)]
mod rf_kill_tests;
#[path = "../../nonos_wifi_client/src/driver/stop.rs"]
pub mod stop;
#[cfg(test)]
mod stop_tests;
#[path = "../../nonos_wifi_client/src/driver/stop_words.rs"]
mod stop_words;
#[path = "../../nonos_wifi_client/src/wipe.rs"]
pub mod wipe;

#[cfg(test)]
mod saved;
#[cfg(test)]
mod stage;

#[cfg(test)]
mod join_tests;
#[cfg(test)]
mod join_words_tests;
#[cfg(test)]
mod link_tail_tests;
#[cfg(test)]
mod pin_tests;
