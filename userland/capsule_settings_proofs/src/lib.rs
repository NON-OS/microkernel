// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the WiFi settings panel. The real panel source is included
//! via #[path] and exercised against synthetic inputs: adapter discovery, the
//! untrusted scan-result parser, and the scans and joins the panel ticks
//! run.

extern crate alloc;

#[path = "../../capsule_settings/src/wifi/adapter_name.rs"]
pub mod adapter_name;
#[path = "../../capsule_settings/src/wifi/driver_ids.rs"]
pub mod driver_ids;
#[path = "../../capsule_settings/src/wifi/interface.rs"]
pub mod interface;
/// The id table of the iwlwifi driver, so the panel has-a-driver rule is
/// held to it.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../capsule_driver_iwlwifi/src/firmware/family.rs"]
mod iwlwifi_family;
#[path = "../../capsule_settings/src/wifi/wifi_class.rs"]
pub mod wifi_class;

/* How often the Wi-Fi and Network pages ask the DHCP client for its lease. */
#[path = "../../capsule_settings/src/wifi/net_poll.rs"]
pub mod net_poll;

/* A page tick asks for a frame only when what the page shows changed. */
#[path = "../../capsule_settings/src/settings/tick_view.rs"]
pub mod tick_view;

/* The line Settings says when the auto-lock time takes. */
#[path = "../../capsule_settings/src/settings/event/auto_lock_said.rs"]
pub mod auto_lock_said;
#[cfg(test)]
mod auto_lock_said_tests;

/* How often a page looks again for hardware that was not there. */
#[path = "../../capsule_settings/src/settings/state/absent.rs"]
pub mod absent;
#[cfg(test)]
mod absent_tests;

/// When Settings reads its stored values in: only after the first frame.
#[path = "../../capsule_settings/src/settings/ready_rule.rs"]
pub mod ready_rule;
#[cfg(test)]
mod ready_rule_tests;

/// The pure WiFi panel modules, grouped so their `super::` references resolve;
/// adapter enumeration calls the broker and stays out.
pub mod wifi;

/// The policy-call error and the pass that reads every stored value when the
/// panel opens; the calls it makes are syscalls and stay out.
pub mod ipc;

// The panel sections and row tables, as the capsule has them.
#[path = "settings_schema.rs"]
pub mod settings;

// The logic of the Bluetooth page, apart from its calls to driver.bt_usb0.
pub mod bluetooth;

// The notes under the rows a person sets, Sound among them.
pub use settings::ui::field_note_user;

pub mod card_text;

/// The text buffers the fields of the panel type into, a character at a time.
pub mod text;

/// The answer a Wi-Fi worker thread hands back to the window thread, as libc
/// keeps it for every app with a worker.
#[path = "../../capsule_settings/src/settings/state/wifi/cursor.rs"]
pub mod wifi_cursor;

#[path = "../../libc/src/thread/handoff.rs"]
pub mod handoff;

/// The saved-network record from `nonos_wifi_client`, driven with keys the
/// tests choose; its vfs and TPM halves are syscalls and stay out.
#[cfg(test)]
mod saved;
#[cfg(test)]
use wifi::{join_wire, network};
#[cfg(test)]
#[path = "../../nonos_wifi_client/src/wipe.rs"]
mod wipe;
/* A join's passphrase on its way to the driver, held in one place. */
#[cfg(test)]
mod secret_mount;

/* The tiers of the Qwen model row, as Settings steps through them. */
#[path = "../../capsule_settings/src/settings/qwen_tier/mod.rs"]
pub mod qwen_tier;

#[cfg(test)]
mod bt_tests;
#[cfg(test)]
#[path = "../../nonos_wifi_core_proofs/src/fuzz_mut.rs"]
mod fuzz_mut;
#[cfg(test)]
mod hover_scroll_tests;
#[cfg(test)]
mod hover_tests;
#[cfg(test)]
pub mod tests;

// The default network as Settings offers it, over nonos_route_choice.
#[path = "../../capsule_settings/src/settings/state/route_offer.rs"]
pub mod route_offer;
#[cfg(test)]
mod route_offer_tests;

// What the Privacy page reads of the sent ledger, without the IPC call.
#[path = "../../capsule_settings/src/settings/state/sent.rs"]
pub mod sent;
#[cfg(test)]
mod sent_tests;

/* The Nym cover line on the Network page: the request it sends net.nym and
 * how it reads the answer. */
#[path = "../../capsule_settings/src/settings/state/nym_cover.rs"]
pub mod nym_cover;
#[cfg(test)]
mod nym_cover_tests;

/* The NDSH request Settings sends the shell for the displays and the
 * accessibility settings, and how it reads the answer. */
#[path = "../../compositor/src/display/arrange_wire.rs"]
pub mod arrange_wire;
#[path = "../../capsule_settings/src/settings/access/shell_wire.rs"]
pub mod shell_wire;
#[cfg(test)]
mod shell_wire_tests;

/* The lease the Network page shows, read from the DHCP client answer. */
#[cfg(test)]
mod lease_read_tests;
pub mod wifi_lease;

#[cfg(test)]
mod search_tests;
