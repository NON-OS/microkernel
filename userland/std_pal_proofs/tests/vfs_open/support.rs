// NONOS Operating System (AGPL-3.0-or-later)
//! Local descriptor and file service fixtures for the PAL open operation.

pub mod fd {
    use std::{cell::Cell, io, os::fd::FromRawFd};

    thread_local! {
        static INSTALLED: Cell<Option<u32>> = const { Cell::new(None) };
    }

    pub enum Backing {
        File { port: u32, handle: u32 },
    }

    pub struct FileDesc(pub i32);

    impl FromRawFd for FileDesc {
        unsafe fn from_raw_fd(fd: i32) -> Self {
            FileDesc(fd)
        }
    }

    pub fn install(Backing::File { port, handle }: Backing) -> io::Result<i32> {
        assert_eq!(port, 7);
        INSTALLED.set(Some(handle));
        Ok(5)
    }

    pub fn take_installed() -> Option<u32> {
        INSTALLED.take()
    }
}

pub mod fs {
    pub mod nonos {
        pub use crate::open_options;

        pub mod transport {
            use std::{io, path::Path};

            pub const BODY_OFF: usize = 24;
            pub const OP_CLOSE: u16 = 2;
            pub const OP_OPEN: u16 = 1;
            pub const O_CREATE: u32 = 1;
            pub const O_TRUNC: u32 = 2;
            pub const O_APPEND: u32 = 4;
            pub const O_EXCL: u32 = 8;
            pub const O_WRITE: u32 = 16;

            pub fn getpid() -> u32 {
                31
            }

            pub fn vfs_port() -> io::Result<u32> {
                Ok(7)
            }

            pub fn path_bytes(path: &Path) -> io::Result<Vec<u8>> {
                Ok(path.as_os_str().as_encoded_bytes().to_vec())
            }

            pub fn call(port: u32, op: u16, body: &[u8], cap: usize) -> io::Result<Vec<u8>> {
                assert_eq!((port, op), (7, OP_OPEN));
                assert_eq!(body[..4], getpid().to_le_bytes());
                let path_end = 5 + usize::from(body[4]);
                let data: &[u8] = match &body[5..path_end] {
                    b"zero" => &[0; 4],
                    b"missing" => &[],
                    b"short" => &[0; 3],
                    b"extra" => &[0; 5],
                    _ => return Err(io::Error::from(io::ErrorKind::NotFound)),
                };
                let mut reply = vec![0; BODY_OFF];
                reply.extend_from_slice(&data[..data.len().min(cap)]);
                Ok(reply)
            }
        }
    }
}
