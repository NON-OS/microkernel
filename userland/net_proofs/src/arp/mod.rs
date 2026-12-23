// NONOS Operating System (AGPL-3.0-or-later)

//! Mounts the ARP cache, inbound handler and sender rules of net.l2 for the
//! proofs.

pub mod packet;
// The real neighbour cache and inbound handler; the style lints of the cache are
// its own choices.
#[allow(clippy::new_without_default)]
#[path = "../../../capsule_net_l2/src/arp/cache/mod.rs"]
pub mod cache;
#[path = "../../../capsule_net_l2/src/arp/handle.rs"]
pub mod handle;
pub use cache::Cache;
pub use handle::{on_inbound, Iface};
#[cfg(test)]
mod cache_tests;
#[cfg(test)]
mod learn_solicit_tests;
#[cfg(test)]
mod rfc826_tests;
#[path = "../../../capsule_net_l2/src/arp/sender.rs"]
pub mod sender;
