//! The handshake of the capsule, its parts mounted public so the test can reach
//! the wire it drives the gateway through.

#[path = "../../../../src/gateway_client/handshake/derive.rs"]
pub mod derive;
#[path = "../../../../src/gateway_client/handshake/ephemeral.rs"]
pub mod ephemeral;
#[path = "../../../../src/gateway_client/handshake/finish.rs"]
pub mod finish;
#[path = "../../../../src/gateway_client/handshake/frame.rs"]
pub mod frame;
#[path = "../../../../src/gateway_client/handshake/init.rs"]
pub mod init;
#[path = "../../../../src/gateway_client/handshake/material.rs"]
pub mod material;
#[path = "../../../../src/gateway_client/handshake/parse_gateway.rs"]
pub mod parse_gateway;
#[path = "../../../../src/gateway_client/handshake/run.rs"]
pub mod run;
#[path = "../../../../src/gateway_client/handshake/seal_material.rs"]
pub mod seal_material;
#[path = "../../../../src/gateway_client/handshake/sizes.rs"]
pub mod sizes;
#[path = "../../../../src/gateway_client/handshake/verify_material.rs"]
pub mod verify_material;
#[path = "../../../../src/gateway_client/handshake/wire.rs"]
pub mod wire;
#[path = "../../../../src/gateway_client/handshake/ws_wire.rs"]
pub mod ws_wire;

pub use run::run_handshake;
pub use wire::Identity;
