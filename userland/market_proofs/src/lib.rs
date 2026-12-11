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

//! The readiness gate of the market capsule, included and exercised.

extern crate alloc;

pub mod bonds;
pub mod install_ready;
pub mod work;

#[path = "../../capsule_market/src/server/handlers/install_ready/find_release.rs"]
pub mod find_release;

#[cfg(test)]
mod abi_v3;
// The request header decode every frame passes before dispatch (protocol/).
#[cfg(test)]
mod protocol;
mod server;
#[cfg(test)]
use abi_v3::chain_hosts;

#[cfg(test)]
mod index_decode_tests;

pub mod release_wire;

pub mod meter;
// The files of the meter name each other from its crate root.
use meter::{budget, channel, error, state};
pub mod store;

pub mod linux_why;

/* The ingest and store of the market for the local publishing proofs, named at
 * the crate root as the capsule names them. */
#[path = "../../capsule_market/src/bootstrap_trust/mod.rs"]
pub mod bootstrap_trust;
#[path = "../../capsule_market/src/ingest/mod.rs"]
pub mod ingest;
#[path = "../../capsule_market/src/store/mod.rs"]
pub mod market_store;
// The pure parts of the market reviews (reviews/), book and pool named as there.
#[path = "../../capsule_market/src/reviews/book.rs"]
pub mod reviews_book;
#[path = "../../capsule_market/src/reviews/mine.rs"]
pub mod reviews_mine;
#[path = "../../capsule_market/src/reviews/pool.rs"]
pub mod reviews_pool;
#[path = "../../capsule_market/src/reviews/status.rs"]
pub mod reviews_status;
#[path = "../../capsule_market/src/reviews/writer.rs"]
pub mod reviews_writer;
use {reviews_book as book, reviews_pool as pool, reviews_writer as writer};
#[cfg(test)]
mod review_book_tests;
// What the market keeps of local listings on disk, its pure part (local_keep/).
#[path = "../../capsule_market/src/local_keep/plain/mod.rs"]
pub mod local_keep;
#[path = "../../capsule_market/src/verify/trait_def.rs"]
mod verify_trait;
pub mod verify {
    pub use crate::verify_trait::{Verdict, Verifier};
}
#[cfg(test)]
mod local_publish_tests;
#[cfg(test)]
mod logo_tests;
#[cfg(test)]
mod proto_hostile;
#[cfg(test)]
mod reason_tests;

#[cfg(test)]
mod readiness_tests;
pub mod terminal;

#[cfg(test)]
mod release_tests;
#[cfg(test)]
mod request_tests;

#[cfg(test)]
mod store_checks;

#[cfg(test)]
mod gate_fit_tests;
#[cfg(test)]
mod readiness_wire_tests;
#[cfg(test)]
mod release_anchor_tests;
#[cfg(test)]
mod release_escrow_tests;
#[cfg(test)]
mod release_package_tests;
#[cfg(test)]
mod store_built_here_tests;
#[cfg(test)]
mod store_hover_box_tests;
#[cfg(test)]
mod store_hover_tests;
#[cfg(test)]
mod store_key_tests;
#[cfg(test)]
mod store_payee_wrap_tests;
#[cfg(test)]
mod store_tab_strip_tests;
#[cfg(test)]
mod store_wrap_tests;
#[cfg(test)]
mod wire_tests;
