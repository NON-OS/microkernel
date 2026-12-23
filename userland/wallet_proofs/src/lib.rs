// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Proofs for the wallet pure on-chain read helpers. The modules below are the
//! real files from `capsule_wallet_nonos`, included verbatim so the harnesses
//! check shipping code rather than a copy. Every property proved here has a
//! matching Lean theorem in `verification/lean/Nonos/Wallet*.lean`.

// The no_std sources of the capsule reach the heap through `alloc`; declaring it
// lets them compile unchanged against the host std.
// The network choice of the person, mapped once (nonos_route_choice).
#[path = "../../route_choice/src/choice.rs"]
pub mod route_choice;

extern crate alloc;

const WALLET: &str = "../capsule_wallet_nonos/src/wallet";

// The rule the requests of the wallet leave by, as nonos_route_link ships it,
// re-exported at the root where its own `crate::pick` paths look for it.
mod route_link;
pub use route_link::{describe, patience, pick, refusal};

#[path = "../../capsule_wallet_nonos/src/wallet/event/hex_digit.rs"]
pub mod hex_digit;
/// The real NOX read helpers. `apr_bps` reads `super::constants`, so `constants`
/// is a sibling module under `nox` exactly as in the wallet.
pub mod nox;

/// The keyring `server` modules the words check names, under the
/// `crate::server` path it is written against.
pub mod server;
/// The key store of the keyring, which holds the opened account key of the wallet. At
/// the crate root, where its own `crate::store` paths look for it.
pub mod store;
pub mod wallet;
/// The errnos of the keyring, under the path its server files name.
mod protocol {
    pub use crate::server::protocol::errno::{EBUSY, EINPROGRESS, EINVAL, ENOENT};
}
/// The one scrub of the keyring, at the crate root where its store and server
/// modules call it as `crate::wipe::wipe`.
#[path = "../../capsule_keyring/src/wipe.rs"]
mod wipe;

// The other mounted files, grouped by meaning and named at the crate root.
mod mounts_custody;
pub use mounts_custody::*;
mod mounts_market;
pub use mounts_market::*;
mod mounts_read;
pub use mounts_read::*;
/// The wallet type roles and the bands they sit in.
#[path = "../../capsule_wallet_nonos/src/wallet/etna"]
pub mod etna {
    pub mod bands;
    pub mod current;
    pub mod face;
    pub mod layout;
    pub mod roles;
    pub mod tokens;
}

pub fn source_root() -> &'static str {
    WALLET
}

#[cfg(kani)]
mod kani;
#[cfg(test)]
mod tests_custody;
#[cfg(test)]
mod tests_market;
#[cfg(test)]
mod tests_net;
#[cfg(test)]
mod tests_send;
