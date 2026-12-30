// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for mixnet route selection and exit discovery. Includes the
//! real capsule source via `#[path]` and drives it over what the live network
//! actually publishes.

extern crate alloc;

#[path = "../../capsule_net_nym/src/topology/draw.rs"]
pub mod draw;
#[path = "../../capsule_net_nym/src/topology/refresh.rs"]
pub mod refresh;

pub mod directory_sync;
pub mod handshake;
pub mod json;
pub mod topology;

#[cfg(test)]
mod base58_tests;
#[cfg(test)]
mod clock_tests;
#[cfg(test)]
mod draw_tests;
#[cfg(test)]
mod handshake_tests;
#[cfg(test)]
mod http_tests;
#[cfg(test)]
mod list_words_tests;
#[cfg(test)]
mod node_admit_tests;
#[cfg(test)]
mod refresh_tests;
#[cfg(test)]
mod requester_tests;
#[cfg(test)]
mod tally_tests;
#[cfg(test)]
mod tls_entry_tests;
#[cfg(test)]
mod tls_words_tests;
