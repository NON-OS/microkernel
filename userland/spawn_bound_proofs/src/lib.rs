// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The kernel `from_vfs/load/bound.rs` and `from_vfs/error.rs`, mounted at
//! their module paths over the capability table of the kernel, beside the
//! the capability arithmetic of verified spawn. What they reach beyond that
//! stands in (`stand_in`). The argument words of a tool start
//! (`tool_capsules/tool_argv.rs`) and the environment rule of a start and
//! its header (`process/core/start_env.rs`, `start_header.rs`) are mounted
//! beside them.

#![cfg(test)]

extern crate alloc;

mod stand_in;
mod tests;

pub use stand_in::{process, security, sys, syscall};

#[path = "../../../src/capabilities/types"]
pub mod capabilities {
    mod as_str;
    pub mod defs;
    mod guard;
    mod table;
    pub use defs::Capability;
}

#[path = "../../../src/process/core/table/ambient.rs"]
mod ambient;
#[path = "../../../src/process/core/argv_bound.rs"]
mod argv_bound;
#[path = "../../../src/process/core/argv_text.rs"]
mod argv_text;
#[path = "../../../src/security/capsule_manifest/verify/caps_bits.rs"]
mod spawn_caps;
#[path = "../../../src/process/core/start_env.rs"]
mod start_env;
#[path = "../../../src/process/core/start_header.rs"]
mod start_header;

#[path = "../../../src/kernel_core"]
pub mod kernel_core {
    pub mod process_spawn {
        pub mod capsule_spawn {
            pub use crate::stand_in::{AttestedParent, SpawnError};
            pub(crate) use from_vfs::load::bound::{
                installed as child_caps, missing as beyond_parent,
            };
            pub mod from_vfs {
                pub mod error;
                pub mod load {
                    pub mod asked;
                    pub mod bound;
                    mod bound_rule;
                }
            }
        }
    }
}

#[path = "../../../src/userspace/tool_capsules/tool_argv.rs"]
mod tool_argv;
#[path = "../../../src/userspace/tool_capsules/bound.rs"]
mod tool_bound;
#[path = "../../../src/userspace/init/tool_runs.rs"]
mod tool_runs;
#[path = "../../../src/userspace/init/tool_wait.rs"]
mod tool_wait;
