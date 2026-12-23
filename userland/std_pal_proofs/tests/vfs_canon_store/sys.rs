// NONOS Operating System (AGPL-3.0-or-later)
//! What canonicalize of nonos-std reaches of the file service as the tool
//! at the run root: the root it is held to, an empty working directory,
//! and a stat that does not follow, each over the store of the test root.

pub mod fs {
    pub mod nonos {
        pub mod ops {
            /// What the walk reads of a stat: the type, link or not.
            pub struct Attr(bool);
            pub struct Type(bool);

            impl Attr {
                #[must_use]
                pub fn file_type(&self) -> Type {
                    Type(self.0)
                }
            }

            impl Type {
                #[must_use]
                pub fn is_symlink(&self) -> bool {
                    self.0
                }
            }

            /// # Errors
            /// The refusal of the file service, by the rule of its walk.
            pub fn lstat(p: &std::path::Path) -> std::io::Result<Attr> {
                crate::lstat(p).map(Attr)
            }
        }

        pub mod transport {
            pub fn cwd_bytes() -> Vec<u8> {
                Vec::new()
            }

            pub fn file_root() -> Option<std::path::PathBuf> {
                Some(std::path::PathBuf::from(crate::R))
            }
        }
    }
}
