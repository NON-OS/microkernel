// NONOS Operating System (AGPL-3.0-or-later)

//! Mounts the net.tcp segment builder, checksum, header, options, parser,
//! sequence math, RTT estimator, send MSS and window rules. The constants
//! these files read come from capsule files that need the protocol module of
//! the capsule, so the ones used here are copied and held to those files by
//! the tests in `tcp_rfc`.

#[path = "../../../capsule_net_tcp/src/tcp/build.rs"]
pub mod build;
#[path = "../../../capsule_net_tcp/src/tcp/checksum.rs"]
pub mod checksum;
#[path = "../../../capsule_net_tcp/src/tcp/header.rs"]
pub mod header;
#[path = "../../../capsule_net_tcp/src/tcp/options.rs"]
pub mod options;
#[path = "../../../capsule_net_tcp/src/tcp/parse.rs"]
pub mod parse;
#[path = "../../../capsule_net_tcp/src/tcp/rtt.rs"]
pub mod rtt;
#[path = "../../../capsule_net_tcp/src/tcp/send_mss.rs"]
pub mod send_mss;
#[path = "../../../capsule_net_tcp/src/tcp/seq.rs"]
pub mod seq;
#[path = "../../../capsule_net_tcp/src/tcp/window.rs"]
pub mod window;

// Matches the capsule constant (tcp/mod.rs).
pub use header::FLAG_FIN;

pub const REASM_MAX_SEGS: usize = 32;
pub const RTO_MIN_MS: u32 = 200;
pub const RTO_MAX_MS: u32 = 60_000;
pub const RTO_INIT_MS: u32 = 1_000;
pub const MSS: usize = 1460;
