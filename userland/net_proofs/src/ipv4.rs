// NONOS Operating System (AGPL-3.0-or-later)

//! Mounts the IPv4 checksum of net.ip.

#[path = "../../capsule_net_ip/src/ipv4/checksum.rs"]
pub mod checksum;
pub use checksum::fold;
