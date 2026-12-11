//! The socket types the framing test mounts, with an owner stub that takes a
//! sender to be its own process.

#[path = "../../../src/sockets/types.rs"]
pub mod types;

/// Stands in for owner.rs, which asks the kernel for the process a thread
/// runs in. The framing never names a socket by its sender, so here a
/// sender is its own process, as owner.rs answers for a pid the kernel no
/// longer names.
pub mod owner {
    pub fn process_of(sender: u32) -> u32 {
        sender
    }
}

pub use types::SocketKey;
