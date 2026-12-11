//! The payload module of the capsule, its parts mounted public so the vectors
//! can reach what the capsule keeps to itself.

#[path = "../../../src/payload/build.rs"]
pub mod build;
#[path = "../../../src/payload/open.rs"]
pub mod open;
#[path = "../../../src/payload/shared.rs"]
pub mod shared;

pub use build::build_payload;
pub use shared::{packet_shared_key, PACKET_KEY_BYTES};
