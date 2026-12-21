// NONOS Operating System (AGPL-3.0-or-later)
//! The frames of the gateway handshake as the capsule reads them: the text
//! frame and its data, and the split of the gateway's reply into its
//! ephemeral key and sealed material.

#[path = "../../capsule_net_nym/src/gateway_client/handshake/frame.rs"]
pub mod frame;
#[path = "../../capsule_net_nym/src/gateway_client/handshake/material.rs"]
pub mod material;
#[path = "../../capsule_net_nym/src/gateway_client/handshake/parse_gateway.rs"]
pub mod parse_gateway;
#[path = "../../capsule_net_nym/src/gateway_client/handshake/sizes.rs"]
pub mod sizes;
