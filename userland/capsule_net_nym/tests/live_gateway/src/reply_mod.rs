//! Reply reassembly and the message layer above it, pulled in by path. The
//! opener needs the key store of the capsule around it, so only what stands alone
//! is taken here.

#[path = "../../../src/reply/assembly.rs"]
pub mod assembly;

#[path = "../../../src/reply/reassemble/mod.rs"]
pub mod reassemble;

#[path = "../../../src/reply/types.rs"]
pub mod types;

#[path = "../../../src/reply/message.rs"]
pub mod message;

pub use message::{reply_message, Reply};
pub use reassemble::{Collected, Reassembly};
pub use types::{TAG_REPLY_DATA, TYPE_REPLY};

/// The data a reply message carries, or nothing when it is a request for
/// more reply blocks or not a reply at all.
pub fn reply_body(message: &[u8]) -> Option<&[u8]> {
    match reply_message(message)? {
        Reply::Data(data) => Some(data),
        Reply::SurbRequest { .. } => None,
    }
}
