// NONOS Operating System (AGPL-3.0-or-later)
//! The module shape of the capsule, so files that reach for
//! `crate::wallet::num` resolve here exactly as they do in the wallet.

/* The guard on the presses that move value or sign. */
pub mod arm;
/* The review gate, which the account refresh holds the token to. */
pub mod act {
    pub use crate::mounts_market::review_gate;
}
#[path = "../../../capsule_wallet_nonos/src/wallet/chain.rs"]
pub mod chain;
/* The capsule event::hex_digit, which a fresh address is read with. */
pub mod event {
    /* The kept record of how a wallet came names the plan by this path. */
    pub mod locking {
        pub use crate::keep_plan;
    }
    pub use crate::address_text;
    pub use crate::hex_digit;
}
#[cfg(test)]
pub mod meter;
pub mod net;
/* The names the nox module of the capsule gives the pure files the fetch reads. */
pub mod nox {
    pub use crate::nox::apr_bps::apr_bps;
    pub use crate::nox::calldata_addr::calldata_addr;
    pub use crate::nox::constants;
    pub use crate::nox::q32_to_u128::q32_to_u128;
    pub use crate::nox::staking::SEL_GET_STAKE_INFO;
}
/* The one gate the wallet copies through: addresses only. */
#[path = "../../../capsule_wallet_nonos/src/wallet/copy/rule.rs"]
pub mod copy_rule;
pub mod num;
#[cfg(test)]
pub use crate::intent;
/* The order module of the capsule, which the terms of the consent name absolutely. */
pub use crate::order;
#[path = "../../../capsule_wallet_nonos/src/wallet/rpc/mod.rs"]
pub mod rpc;
/* What can be pressed, as the guard names it. */
pub mod screen;
pub mod send;
#[cfg(test)]
pub mod settle;
/* The pool address check the copy rule names by its capsule path. */
pub mod shield {
    pub use crate::shield::pool_reply;
}
pub mod state;
pub mod swap;
pub mod vault;
