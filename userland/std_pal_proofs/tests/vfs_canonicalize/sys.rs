// NONOS Operating System (AGPL-3.0-or-later)
//! What canonicalize.rs names of `crate::sys`: the stat of the model, and
//! its working directory and file root.

pub mod fs {
    pub mod nonos {
        pub mod ops {
            pub fn stat(p: &std::path::Path) -> std::io::Result<()> {
                crate::model::with(|m| m.stat(p))
            }
        }

        pub mod transport {
            pub fn cwd_bytes() -> Vec<u8> {
                crate::model::with(|m| m.cwd.as_bytes().to_vec())
            }

            pub fn file_root() -> Option<std::path::PathBuf> {
                crate::model::with(|m| m.root.map(std::path::PathBuf::from))
            }
        }
    }
}
