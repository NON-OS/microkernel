// NONOS Operating System (AGPL-3.0-or-later)

//! Mounts the IPv4 header code of net.ip: the checksum, the address rules,
//! the parser and the builder, each from its own file, as siblings so their
//! `super::` paths resolve.

#[path = "../../capsule_net_ip/src/ipv4/checksum.rs"]
pub mod checksum;
pub use checksum::fold;

#[path = "../../capsule_net_ip/src/ipv4/addr.rs"]
pub mod addr;

#[path = "../../capsule_net_ip/src/ipv4/header.rs"]
pub mod header;

#[path = "../../capsule_net_ip/src/ipv4/parse.rs"]
pub mod parse;

#[path = "../../capsule_net_ip/src/ipv4/build.rs"]
pub mod build;
