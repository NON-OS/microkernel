// NONOS Operating System (AGPL-3.0-or-later)

//! The things the included driver files take from `nonos_libc`.

// The real libc register accessors and DMA barriers, mounted so the driver
// files under test reach a device through the code they ship with.
#[path = "../../../libc/src/broker/dma_order.rs"]
mod dma_order;
#[path = "../../../libc/src/broker/mmio_access.rs"]
mod mmio_access;
pub use dma_order::{dma_mb, dma_rmb, dma_wmb};
pub use mmio_access::{
    mmio_read16, mmio_read32, mmio_read64, mmio_read8, mmio_write16, mmio_write32, mmio_write64,
    mmio_write8,
};

/// The debug line of the driver (`status::debug`): written nowhere in the proofs.
pub fn mk_debug(_buf: *const u8, _len: usize) -> i64 {
    0
}

mod battery;
mod broker;
mod services;
mod time;
pub use battery::*;
pub mod types;
pub use broker::*;
pub use services::*;
pub use time::*;

mod safe_forms;
pub use safe_forms::*;

// The real turn a serve loop takes after a receive, mounted so `serve/run.rs`
// parks on the same answers it does in the capsule.
#[path = "../../../libc/src/bringup/recv_turn.rs"]
mod recv_turn;

/// Whether the serve loop has a message to serve after a receive returned
/// `rc`; one that failed at once sleeps first (`bringup/run.rs`).
pub fn recv_ready(rc: i64) -> bool {
    match recv_turn::recv_turn(rc) {
        recv_turn::RecvTurn::Serve => true,
        recv_turn::RecvTurn::Again => false,
        recv_turn::RecvTurn::Park => {
            let _ = mk_idle_ms(recv_turn::RECV_PARK_MS);
            false
        }
    }
}
