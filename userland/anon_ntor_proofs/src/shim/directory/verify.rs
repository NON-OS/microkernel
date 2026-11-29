// NONOS Operating System (AGPL-3.0-or-later)
//! The capsule's directory/verify, with the pool call answered on the host by
//! the crypto capsule's own RSA scheme code.

#[path = "../../../../capsule_net_anon/src/directory/verify/anchor.rs"]
pub mod anchor;
#[path = "../../../../capsule_net_anon/src/directory/verify/cert.rs"]
pub mod cert;
#[path = "../../../../capsule_net_anon/src/directory/verify/consensus.rs"]
pub mod consensus;
#[path = "../../../../capsule_net_anon/src/directory/verify/counted.rs"]
pub mod counted;
#[path = "../../../../capsule_net_anon/src/directory/verify/span.rs"]
pub mod span;
#[path = "../../../../capsule_net_anon/src/directory/verify/spki.rs"]
pub mod spki;

pub use anchor::{check, AnchorError};
pub use cert::{parse, AuthorityCert};
pub use consensus::{quorum, QuorumError};

/// The pool call, answered by the crypto capsule's scheme code.
#[path = "verify/pool.rs"]
pub mod pool;
