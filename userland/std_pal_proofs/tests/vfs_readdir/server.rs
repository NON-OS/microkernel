// NONOS Operating System (AGPL-3.0-or-later)
//! The list handler of the file service with its wire types as shipped, so
//! the flag std sends and the reply it reads are the ones the server knows.

#[path = "../../../capsule_vfs/src/protocol/encode.rs"]
mod encode;
#[path = "../../../capsule_vfs/src/protocol/errno.rs"]
pub mod errno;
#[path = "../../../capsule_vfs/src/server/handlers/list.rs"]
pub mod handlers;
#[path = "../../../capsule_vfs/src/protocol/types.rs"]
pub mod types;

pub mod protocol {
    pub use super::encode::encode_response;
    pub use super::errno::EINVAL;
    pub use super::types::{
        Request, LIST_CHILDREN, LIST_LINKS, MAX_LIST_BYTES, MAX_PATH_BYTES, OP_LIST,
    };
}

#[path = "../../../capsule_vfs/src/server/handlers/path/normalize.rs"]
mod normalize;
#[path = "../../../capsule_vfs/src/server/handlers/path/normalize_to_buffer.rs"]
mod normalize_to_buffer;
use normalize_to_buffer::normalize_to_buffer;

mod path {
    pub(crate) use super::normalize::normalize;
}

mod util {
    use super::errno::{EACCES, EINVAL};

    // handlers/util.rs split_caller for a sender that names itself, each
    // process its own group.
    pub fn split_caller(payload: &[u8], sender: u32) -> Result<(u32, &[u8]), i32> {
        let (pid, rest) = payload.split_first_chunk::<4>().ok_or(EINVAL)?;
        if u32::from_le_bytes(*pid) != sender {
            return Err(EACCES);
        }
        Ok((sender, rest))
    }
}
