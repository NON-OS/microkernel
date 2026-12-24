// NONOS Operating System (AGPL-3.0-or-later)
//! Produce stat replies through the file service handler and wire encoder.

#[path = "../../../capsule_vfs/src/protocol/encode.rs"]
mod encode;
#[path = "../../../capsule_vfs/src/server/handlers/stat.rs"]
mod stat;

mod types {
    pub const HDR_LEN: usize = 20;
    pub const MAGIC: u32 = 0x4e4f_5646;
    pub const VERSION: u16 = 1;
}

pub mod protocol {
    pub use super::encode::encode_response;

    pub const EINVAL: i32 = -22;
    pub const MAX_PATH_BYTES: u32 = 256;
    pub const OP_STAT: u16 = 5;
    pub const REQ_NOFOLLOW: u16 = 1 << 0;

    pub struct Request<'a> {
        pub flags: u16,
        pub request_id: u32,
        pub payload: &'a [u8],
    }
}

pub mod store {
    pub struct Store;

    pub struct Times {
        pub accessed: u64,
        pub born: u64,
    }

    impl Store {
        pub fn stat(&self, _: &str) -> Result<(u64, bool, u64, u16), i32> {
            Ok((5, true, 10, 0o700))
        }

        pub fn times(&self, _: &str) -> Result<Times, i32> {
            Ok(Times { accessed: 20, born: 30 })
        }

        pub fn ino(&self, _: &str) -> Result<u64, i32> {
            Ok(99)
        }

        // A link stands at `l` alone: 7 bytes of target, modified at 41,
        // accessed at 42, born at 43.
        pub fn link_stat(&self, path: &str) -> Option<(u64, [u64; 3], u64)> {
            (path == "l").then_some((7, [41, 42, 43], 77))
        }
    }
}

mod path {
    pub fn is_read_only(_: &str) -> bool {
        false
    }

    pub fn normalize(path: &str) -> Option<String> {
        Some(path.to_owned())
    }
}

mod util {
    pub fn map_store_err(error: i32) -> i32 {
        error
    }

    pub fn split_caller(payload: &[u8], pid: u32) -> Result<(u32, &[u8]), i32> {
        assert_eq!(payload[..4], pid.to_le_bytes());
        Ok((pid, &payload[4..]))
    }
}

/// The reply of the stat handler for `path` asked with request `flags`.
pub fn reply(flags: u16, path: &[u8]) -> Vec<u8> {
    let mut payload = vec![31, 0, 0, 0, u8::try_from(path.len()).unwrap()];
    payload.extend_from_slice(path);
    let request = protocol::Request { flags, request_id: 0, payload: &payload };
    stat::stat(&mut store::Store, request, 31)
}
