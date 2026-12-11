// NONOS Operating System (AGPL-3.0-or-later)

//! Mounts net.tcp out-of-order reassembly buffer.

// Style lints below are the choices of the real reassembly code.
#[allow(clippy::new_without_default, clippy::while_let_loop)]
#[path = "../../../capsule_net_tcp/src/state/reasm/mod.rs"]
pub mod reasm;
