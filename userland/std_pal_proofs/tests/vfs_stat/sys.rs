// NONOS Operating System (AGPL-3.0-or-later)
//! What stat.rs names of `crate::sys`: its metadata type, and a transport
//! whose stat replies come from the shipped handler of server.rs or are
//! malformed on purpose, by the path asked.

pub mod fs {
    pub mod nonos {
        pub mod attr {
            pub struct FileAttr(pub u64, pub bool, pub [u64; 3], pub bool, pub bool);

            impl FileAttr {
                pub fn new(size: u64, dir: bool, times: [u64; 3], writable: bool) -> Self {
                    Self(size, dir, times, writable, false)
                }

                pub fn link(self) -> Self {
                    Self(self.0, false, self.2, self.3, true)
                }
            }
        }

        pub mod transport {
            use std::{io, path::Path};

            pub const BODY_OFF: usize = 24;
            pub const OP_STAT: u16 = 5;
            pub const REQ_NOFOLLOW: u16 = 1;

            /// No file root: the caller is not rooted.
            pub fn file_root() -> Option<std::path::PathBuf> {
                None
            }

            pub fn getpid() -> u32 {
                31
            }

            pub fn vfs_port() -> io::Result<u32> {
                Ok(7)
            }

            pub fn path_body(_pid: u32, path: &Path) -> io::Result<Vec<u8>> {
                Ok(path.as_os_str().as_encoded_bytes().to_vec())
            }

            pub fn call_flagged(
                port: u32,
                op: u16,
                flags: u16,
                body: &[u8],
                cap: usize,
            ) -> io::Result<Vec<u8>> {
                assert_eq!((port, op), (7, OP_STAT));
                let mut reply = vec![0; BODY_OFF];
                match body {
                    b"present" | b"l" => {
                        let path = if body == b"l" { b"l" } else { b"a" };
                        reply = crate::server::reply(flags, path);
                        assert!(cap >= reply.len() - BODY_OFF);
                    }
                    b"metadata-prefix" => reply.resize(BODY_OFF + 36, 0),
                    b"one-byte-short" => reply.resize(BODY_OFF + 47, 0),
                    b"one-byte-extra" => reply.resize(BODY_OFF + 49, 0),
                    b"truncated" => reply.push(0),
                    b"absent" => return Err(io::Error::from(io::ErrorKind::NotFound)),
                    b"denied" => return Err(io::Error::from(io::ErrorKind::PermissionDenied)),
                    b"timed-out" => return Err(io::Error::from(io::ErrorKind::TimedOut)),
                    _ => return Err(io::Error::from(io::ErrorKind::InvalidInput)),
                }
                reply.truncate(BODY_OFF + cap);
                Ok(reply)
            }

            pub fn read_u32(b: &[u8], at: usize) -> u32 {
                u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
            }

            pub fn err(message: &'static str) -> io::Error {
                io::Error::other(message)
            }
        }
    }
}

pub mod pal {
    pub use crate::errno;

    pub mod cwd {
        /// The paths these tests name are taken as they stand.
        pub fn absolute(p: &std::path::Path) -> std::path::PathBuf {
            p.to_path_buf()
        }
    }
}
