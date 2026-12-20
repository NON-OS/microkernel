// NONOS Operating System (AGPL-3.0-or-later)

//! Mounts the IPv4 receive side of net.ip: the checksum, the address rules
//! and the header parser, each from its own file, as siblings so the
//! `super::` paths of the parser resolve. The header builder stays out: the
//! egress path is held by its own tests, not by what a peer may send.

#[path = "../../capsule_net_ip/src/ipv4/checksum.rs"]
pub mod checksum;
pub use checksum::fold;

#[path = "../../capsule_net_ip/src/ipv4/addr.rs"]
pub mod addr;

#[path = "../../capsule_net_ip/src/ipv4/header.rs"]
pub mod header;

#[path = "../../capsule_net_ip/src/ipv4/parse.rs"]
pub mod parse;
