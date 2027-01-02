// NONOS Operating System (AGPL-3.0-or-later)
//! The setup module of net.core without its word on a machine with no card.

#[path = "../../capsule_net_core/src/setup/bound.rs"]
mod bound;
#[path = "../../capsule_net_core/src/setup/candidates.rs"]
mod candidates;
#[path = "../../capsule_net_core/src/setup/discover.rs"]
mod discover;
#[path = "../../capsule_net_core/src/setup/log.rs"]
mod log;
#[path = "../../capsule_net_core/src/setup/reevaluate.rs"]
mod reevaluate;
#[path = "../../capsule_net_core/src/setup/sweep.rs"]
mod sweep;

pub use bound::bound_port;
pub use reevaluate::reevaluate;

/// Bind `port` past the sweep, for a proof of one driver; 0 for none.
pub fn bind_port(port: u32) {
    bound::BOUND_PORT.store(port, core::sync::atomic::Ordering::SeqCst);
}
