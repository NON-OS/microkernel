// NONOS Operating System (AGPL-3.0-or-later)
//! The iface module of net.core without its ICMP socket, which no lease needs.

#[path = "../../capsule_net_core/src/iface/build.rs"]
pub mod build;
#[path = "../../capsule_net_core/src/iface/dhcp/mod.rs"]
pub mod dhcp;
#[path = "../../capsule_net_core/src/iface/lease_wait.rs"]
pub mod lease_wait;
#[path = "../../capsule_net_core/src/iface/link_watch.rs"]
pub mod link_watch;
#[path = "../../capsule_net_core/src/iface/no_lease.rs"]
pub mod no_lease;
#[path = "../../capsule_net_core/src/iface/poll.rs"]
pub mod poll;
#[path = "../../capsule_net_core/src/iface/relink.rs"]
pub mod relink;
