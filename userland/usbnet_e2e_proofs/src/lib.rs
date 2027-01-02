// NONOS Operating System (AGPL-3.0-or-later)
//! USB network adapters from end to end. The drivers, their service loop
//! and the device, DHCP and link code of net.core are the shipped files; the
//! controller, the adapters and the router behind them are models.

extern crate alloc;

// The drivers, and their glue to driver.xhci0.
#[path = "../../capsule_driver_ax88179/src/ax/mod.rs"]
pub mod ax;
#[path = "../../capsule_driver_cdc_ecm/src/ecm/mod.rs"]
pub mod ecm;
#[path = "../../capsule_driver_rtl8153/src/glue.rs"]
mod glue;
#[path = "../../capsule_driver_cdc_ncm/src/ncm/mod.rs"]
pub mod ncm;
#[path = "../../capsule_driver_rndis/src/rndis/mod.rs"]
pub mod rndis;
#[path = "../../capsule_driver_rtl8153/src/rtl/mod.rs"]
pub mod rtl;
#[path = "../../capsule_driver_cdc_ecm/src/xhci_claim.rs"]
mod xhci_claim;
#[path = "../../capsule_driver_ax88179/src/xhci_glue.rs"]
mod xhci_glue;

// net.core from the NIC up to the lease.
#[path = "../../capsule_net_core/src/device/mod.rs"]
pub mod device;
pub mod iface;
#[path = "../../capsule_net_core/src/protocol/mod.rs"]
pub mod protocol;
#[path = "../../capsule_net_core/src/sent.rs"]
pub mod sent;
pub mod setup;
#[path = "../../capsule_net_core/src/state/mod.rs"]
pub mod state;

// What those files ask of the rest of net.core.
mod rest;
pub use rest::{handles, listeners, server, udp_ports};

// The adapters as the proofs of each driver model them.
#[cfg(test)]
#[path = "../../rtl8153_proofs/src/adapter.rs"]
pub mod adapter;
#[cfg(test)]
#[path = "../../ax88179_proofs/src/chip.rs"]
pub mod ax_chip;
#[cfg(test)]
#[path = "../../rtl8153_proofs/src/chip/mod.rs"]
pub mod chip;
#[cfg(test)]
#[path = "../../cdc_ncm_proofs/src/device.rs"]
pub mod ncm_device;
#[cfg(test)]
#[path = "../../rndis_proofs/src/device.rs"]
pub mod rndis_messages;
#[cfg(test)]
#[path = "../../cdc_ncm_proofs/src/spec.rs"]
pub mod spec;

#[cfg(test)]
pub mod cable;
#[cfg(test)]
pub mod client;
#[cfg(test)]
pub mod desk;
#[cfg(test)]
pub mod driver;
#[cfg(test)]
pub mod host;
#[cfg(test)]
pub mod host_ops;
#[cfg(test)]
pub mod inbox;
#[cfg(test)]
pub mod kinds;
#[cfg(test)]
pub mod port;
#[cfg(test)]
pub mod router;
#[cfg(test)]
pub mod router_dhcp;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub mod world;
