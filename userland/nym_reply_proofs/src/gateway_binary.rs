// NONOS Operating System (AGPL-3.0-or-later)
//! The encrypted binary frames of the gateway as net.nym reads them: the
//! layout, the unwrap under the shared key, and which kinds are taken.

#[path = "../../capsule_net_nym/src/gateway_client/binary/kinds.rs"]
pub mod kinds;
#[path = "../../capsule_net_nym/src/gateway_client/binary/parse.rs"]
pub mod parse;
#[path = "../../capsule_net_nym/src/gateway_client/binary/response.rs"]
pub mod response;
