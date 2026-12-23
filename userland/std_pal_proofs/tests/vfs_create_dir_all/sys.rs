// NONOS Operating System (AGPL-3.0-or-later)
//! What `stat.rs` and `root_dir.rs` name of `crate::sys`, over the store of
//! `store.rs`.

pub mod fs {
    pub mod nonos {
        pub mod attr {
            /// The size and whether a folder, as stat.rs makes them.
            pub struct FileAttr(pub u64, pub bool);

            impl FileAttr {
                pub fn new(size: u64, dir: bool, _times: [u64; 3], _writable: bool) -> Self {
                    Self(size, dir)
                }

                pub fn link(self) -> Self {
                    self
                }
            }
        }

        pub mod transport {
            use std::{io, path::Path, path::PathBuf};

            pub const BODY_OFF: usize = 24;
            pub const OP_STAT: u16 = 5;
            pub const REQ_NOFOLLOW: u16 = 1;
            /// The size every folder of the store reports, so a stat the
            /// store answered is told from one read as a folder above the root.
            pub const STORED: u64 = 9;

            pub fn getpid() -> u32 {
                31
            }

            pub fn vfs_port() -> io::Result<u32> {
                Ok(7)
            }

            pub fn path_body(_pid: u32, path: &Path) -> io::Result<Vec<u8>> {
                let path = path.to_str().ok_or_else(|| io::Error::other("no utf-8"))?;
                Ok(path.as_bytes().to_vec())
            }

            pub fn call_flagged(
                _: u32,
                op: u16,
                _: u16,
                body: &[u8],
                _: usize,
            ) -> io::Result<Vec<u8>> {
                assert_eq!(op, OP_STAT);
                let path = std::str::from_utf8(body).expect("a path");
                crate::store::STORE.with(|s| s.borrow().stat(path))?;
                let mut reply = vec![0; BODY_OFF + 48];
                reply[BODY_OFF..BODY_OFF + 8].copy_from_slice(&STORED.to_le_bytes());
                reply[BODY_OFF + 8] = 1;
                Ok(reply)
            }

            pub fn file_root() -> Option<PathBuf> {
                crate::store::STORE.with(|s| s.borrow().root.as_ref().map(PathBuf::from))
            }

            pub fn read_u32(b: &[u8], at: usize) -> u32 {
                u32::from_le_bytes(b[at..at + 4].try_into().expect("four bytes"))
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
        use std::path::{Path, PathBuf};

        /// Every path these tests name is absolute and normal already.
        pub fn absolute(p: &Path) -> PathBuf {
            assert!(p.is_absolute(), "{}", p.display());
            p.to_path_buf()
        }
    }
}
