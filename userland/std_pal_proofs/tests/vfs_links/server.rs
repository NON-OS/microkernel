// NONOS Operating System (AGPL-3.0-or-later)
//! The link handlers of the file service, run as shipped over the store of
//! store.rs, so a request std builds is read by the parser that serves it.

#[path = "../../../capsule_vfs/src/protocol/encode.rs"]
mod encode;
#[path = "../../../capsule_vfs/src/server/handlers/links.rs"]
pub mod handlers;

mod types {
    pub const HDR_LEN: usize = 20;
    pub const MAGIC: u32 = 0x4e4f_5646;
    pub const VERSION: u16 = 1;
}

pub mod protocol {
    pub use super::encode::encode_response;

    // capsule_vfs/src/protocol/errno.rs and types.rs, for the errnos and
    // ops the handlers and util below name.
    pub const EPERM: i32 = -1;
    pub const ENOENT: i32 = -2;
    pub const EACCES: i32 = -13;
    pub const EEXIST: i32 = -17;
    pub const ENOTDIR: i32 = -20;
    pub const EINVAL: i32 = -22;
    pub const ENOSPC: i32 = -28;
    pub const ENAMETOOLONG: i32 = -36;
    pub const OP_SYMLINK: u16 = 31;
    pub const OP_READLINK: u16 = 32;

    pub struct Request<'a> {
        pub flags: u16,
        pub request_id: u32,
        pub payload: &'a [u8],
    }
}

#[path = "../../../capsule_vfs/src/server/handlers/path/normalize.rs"]
mod normalize;
#[path = "../../../capsule_vfs/src/server/handlers/path/normalize_to_buffer.rs"]
mod normalize_to_buffer;
use normalize_to_buffer::normalize_to_buffer;

#[path = "../../../capsule_vfs/src/server/handlers/path/is_read_only.rs"]
mod is_read_only;

#[test]
fn the_trees_of_the_image_are_read_only_and_load_from_the_disk() {
    use is_read_only::{encloses_read_only, is_read_only, never_staged};
    for tree in ["/usr", "/usr/lib/x", "/bin", "/bin/x", "/capsules/x"] {
        assert!(is_read_only(tree) && !never_staged(tree), "{tree}");
    }
    assert!(!is_read_only("/usrx") && !is_read_only("/tmp/usr"));
    assert!(never_staged("/etc/nonos-recon/key"));
    assert!(encloses_read_only("/") && encloses_read_only("/etc") && !encloses_read_only("/usr"));
}

mod path {
    pub(crate) use super::is_read_only::is_read_only;
    pub(crate) use super::normalize::normalize;
}

// server/handlers/util.rs asks the kernel for the thread group of a pid,
// which a host has no kernel for; the errno of each refusal the link store
// gives is the one that file answers.
mod util {
    use super::protocol::{EACCES, EEXIST, EINVAL, ENAMETOOLONG, ENOENT, ENOSPC, ENOTDIR, EPERM};
    use crate::store::StoreError;

    pub fn map_store_err(e: StoreError) -> i32 {
        match e {
            StoreError::NotFound => ENOENT,
            StoreError::Full => ENOSPC,
            StoreError::AccessDenied => EACCES,
            StoreError::Exists => EEXIST,
            StoreError::NotDir => ENOTDIR,
            StoreError::Inval => EINVAL,
            StoreError::NotPermitted => EPERM,
            StoreError::NameTooLong => ENAMETOOLONG,
        }
    }

    pub fn split_caller(payload: &[u8], sender: u32) -> Result<(u32, &[u8]), i32> {
        let (pid, rest) = payload.split_first_chunk::<4>().ok_or(EINVAL)?;
        if u32::from_le_bytes(*pid) != sender {
            return Err(EACCES);
        }
        Ok((sender, rest))
    }
}
