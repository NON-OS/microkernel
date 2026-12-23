// NONOS Operating System (AGPL-3.0-or-later)
//! What std reports for a net.sockets status and how its bind looks for a
//! free port, at the paths std names them: the table, the op codes and the
//! port search, with the call to net.sockets played by net_bind_fake.rs.

#[path = "../../../toolchain/nonos-std/sys/net/connection/nonos/transport/consts.rs"]
pub mod consts;
#[path = "../../../toolchain/nonos-std/sys/net/connection/nonos/transport/ephemeral.rs"]
pub mod ephemeral;
#[path = "../../../toolchain/nonos-std/sys/net/connection/nonos/transport/gai.rs"]
pub mod gai;
#[path = "../../../toolchain/nonos-std/sys/net/connection/nonos/transport/status.rs"]
pub mod status;

pub use crate::net_bind_fake::{endpoint, err, sk};
