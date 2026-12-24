// NONOS Operating System (AGPL-3.0-or-later)
//! What meta.rs names of `crate::sys`: permissions, times, and a transport
//! that records each request and answers as the file service does.

pub mod fs {
    pub mod nonos {
        pub mod attr {
            pub struct FilePermissions;

            impl FilePermissions {
                pub fn readonly(&self) -> bool {
                    false
                }
            }
        }

        pub mod ops {
            pub fn stat(_: &std::path::Path) -> std::io::Result<crate::sys::Attr> {
                Err(crate::err::err("no stat in this test"))
            }
        }

        pub mod times {
            pub struct FileTimes(pub [u64; 2]);

            impl FileTimes {
                pub fn words(&self) -> std::io::Result<[u64; 2]> {
                    Ok(self.0)
                }
            }
        }

        pub mod transport {
            use std::{io, path::Path};

            pub const OP_CHMOD: u16 = 15;
            pub const OP_SETTIMES: u16 = 27;
            pub const REQ_NOFOLLOW: u16 = 1;

            pub fn getpid() -> u32 {
                31
            }

            pub fn vfs_port() -> io::Result<u32> {
                Ok(7)
            }

            pub fn path_body(_: u32, p: &Path) -> io::Result<Vec<u8>> {
                Ok(p.as_os_str().as_encoded_bytes().to_vec())
            }

            pub fn call(port: u32, op: u16, body: &[u8], cap: usize) -> io::Result<Vec<u8>> {
                call_flagged(port, op, 0, body, cap)
            }

            // As capsule_vfs answers SETTIMES at the own link `/tmp/l`, set
            // either way, and at `/tmp/theirs`, a link of another process:
            // EACCES asked not to follow (store/fdtable/link_times.rs).
            pub fn call_flagged(
                _: u32,
                op: u16,
                flags: u16,
                body: &[u8],
                _: usize,
            ) -> io::Result<Vec<u8>> {
                crate::SENT.with(|s| s.borrow_mut().push((op, flags, body.to_vec())));
                if body.starts_with(b"/tmp/theirs") && flags & REQ_NOFOLLOW != 0 {
                    return Err(crate::err::vfs_err(-13));
                }
                Ok(Vec::new())
            }
        }
    }
}

// set_perm reads the type of the file; no test here sets permissions.
pub struct Attr;

impl Attr {
    pub fn file_type(&self) -> &Self {
        self
    }

    pub fn is_dir(&self) -> bool {
        false
    }
}
