// NONOS Operating System (AGPL-3.0-or-later)
//! What canonicalize.rs names of `crate::sys`: the stat of the model that
//! does not follow, and its working directory and file root.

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
            /// The refusal of the model, as the file service answers.
            pub fn lstat(p: &std::path::Path) -> std::io::Result<Attr> {
                crate::model::with(|m| m.lstat(p)).map(Attr)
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
