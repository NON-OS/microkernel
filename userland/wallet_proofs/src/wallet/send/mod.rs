// NONOS Operating System (AGPL-3.0-or-later)
//! The pure rules of a public payment: the gas limit and the fee a payment
//! may be signed on, and what a broadcast came to.

#[path = "../../../../capsule_wallet_nonos/src/wallet/send/dear.rs"]
pub mod dear;
#[path = "../../../../capsule_wallet_nonos/src/wallet/send/gas.rs"]
pub mod gas;
#[path = "../../../../capsule_wallet_nonos/src/wallet/send/outcome.rs"]
pub mod outcome;
/* The ledger, mounted at the crate root, where the intent files name it. */
pub use crate::sent;
#[path = "../../../../capsule_wallet_nonos/src/wallet/send/sender.rs"]
pub mod sender;
