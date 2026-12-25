// NONOS Operating System (AGPL-3.0-or-later)
//! The command language core that ships in the nonos_shell library. These
//! mounts drive the real files of the library; the moved files name their
//! helpers by the crate paths of the library (`crate::flags`, `crate::util`),
//! which the crate root re-exports from here for the mounts to resolve.

#[path = "../../nonos_shell/src/flags/mod.rs"]
pub mod flags_inner;
pub use flags_inner as flags;

#[path = "../../nonos_shell/src/util/format_u64.rs"]
mod util_format_u64;
#[path = "../../nonos_shell/src/util/is_space.rs"]
mod util_is_space;

pub mod util {
    pub use super::util_format_u64::format_u64;
    pub use super::util_is_space::is_space;
}

/// How the flag errors show a name: the library's own files.
#[path = "../../nonos_shell/src/edit"]
pub mod edit {
    pub mod shown;
    pub mod width;
    pub mod width_table;
}

pub mod command {
    pub use super::flags_inner as flags;
}
