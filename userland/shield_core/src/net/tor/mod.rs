// NONOS Operating System (AGPL-3.0-or-later)
//! The anonymity network, as the phones' `net::tor` presents it.
//!
//! The phones run an embedded Tor. NONOS has its own networks, chosen once
//! for the whole machine: the Nym mixnet or Tor. This module
//! keeps the phones' interface, `Tor`, `Purpose`, `TorStream` and `tls`, so
//! every caller above it is the phones' code unchanged, and carries each
//! stream over the chosen network through `nonos_route_link`. Its route is
//! `ShieldRoute`, with no Direct case: a Direct default goes over Nym, else
//! Tor, and with neither running, or the chosen one down, it refuses.
//!
//! A `.onion` address, a lander's among them, is reached over Tor: the route
//! link sends it through net.anon whatever the default network is.

mod network;
#[cfg(any(test, target_vendor = "nonos"))]
mod patience;
mod purpose;
mod route;
mod stream;
mod tls;

#[cfg(target_vendor = "nonos")]
mod shield_route;
#[cfg(target_vendor = "nonos")]
use nonos_route_link::Route;

pub use network::{as_account, Tor};
pub use purpose::Purpose;
pub use stream::TorStream;
pub use tls::{tls, TlsStream};
