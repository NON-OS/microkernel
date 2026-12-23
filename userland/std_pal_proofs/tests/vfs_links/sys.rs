// NONOS Operating System (AGPL-3.0-or-later)
//! The corner of `crate::sys` the link ops name: no hard links, a working
//! directory of /tmp, and the transport of transport.rs.

pub fn unsupported<T>() -> std::io::Result<T> {
    Err(std::io::ErrorKind::Unsupported.into())
}

pub mod pal {
    pub mod cwd {
        pub fn get() -> std::path::PathBuf {
            "/tmp".into()
        }
    }
}

pub mod fs {
    pub mod nonos {
        pub use crate::transport;
    }
}
