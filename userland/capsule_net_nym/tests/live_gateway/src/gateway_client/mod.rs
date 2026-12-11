//! Just enough of the capsule `gateway_client` for the handshake to compile
//! against unchanged sources. The handshake files below are the real ones, pulled
//! in by path rather than copied, so this test cannot drift from what ships.

pub mod ws;

#[path = "handshake_mod.rs"]
pub mod handshake;
