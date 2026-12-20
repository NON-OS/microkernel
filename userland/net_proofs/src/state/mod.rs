// NONOS Operating System (AGPL-3.0-or-later)

//! Mounts the net.tcp out-of-order reassembly buffer and retransmit queue.

// Style lints below are the choices of the real reassembly code.
#[allow(clippy::new_without_default, clippy::while_let_loop)]
#[path = "../../../capsule_net_tcp/src/state/reasm/mod.rs"]
pub mod reasm;
#[path = "../../../capsule_net_tcp/src/state/retx.rs"]
pub mod retx;
