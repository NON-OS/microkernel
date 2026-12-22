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

//! The start rule (src/security/local_build/start_rule.rs), the named start
//! of a tool image after it (named_rule.rs), its form word (named_word.rs)
//! and its packs (named_pack.rs), the tool form a pack tree is refused
//! (named_only.rs), the root of a child a tool starts
//! (child_root.rs) and the two steps of the tool form around the copies
//! (tool_admit.rs, tool_again.rs) with the name of each refusal
//! (tool_why.rs), the kind of a
//! LocalSign holder (holder_kind.rs), the mask of the install words
//! (sign_mask.rs) and the reader of a file root the rule
//! is asked with (src/process/core/pcb_hold.rs), as the kernel
//! runs them, at the path the kernel gives the rule, so a mounted call site
//! names it as the kernel does; the tool trees are named at their kernel
//! path too. Mounted outside the test build so the Kani harnesses reach
//! them; the host tests are in process/local_build.

#[path = "../../../../../src/security/local_build/child_root.rs"]
pub mod child_root;
#[path = "../../../../../src/security/local_build/holder_kind.rs"]
pub mod holder_kind;
#[path = "../../../../../src/security/local_build/named_only.rs"]
pub mod named_only;
#[path = "../../../../../src/security/local_build/named_pack.rs"]
pub mod named_pack;
#[path = "../../../../../src/security/local_build/named_rule.rs"]
pub mod named_rule;
#[path = "../../../../../src/security/local_build/named_word.rs"]
pub mod named_word;
#[path = "../../../../../src/security/local_build/no_grant.rs"]
pub mod no_grant;
#[path = "../../../../../src/process/core/pcb_hold.rs"]
pub mod pcb_hold;
#[path = "../../../../../src/security/local_build/sign_mask.rs"]
pub mod sign_mask;
#[path = "../../../../../src/security/local_build/start_rule.rs"]
pub mod start_rule;
#[path = "../../../../../src/security/local_build/tool_admit.rs"]
pub mod tool_admit;
#[path = "../../../../../src/security/local_build/tool_again.rs"]
pub mod tool_again;
#[path = "../../../../../src/security/local_build/tool_why.rs"]
pub mod tool_why;
pub use super::local_build_rules::rules;
pub use super::local_build_tools::tool_trees;

#[cfg(kani)]
#[path = "../../../../../src/syscall/microkernel/capability/grant_rule.rs"]
mod grant_rule;
#[cfg(kani)]
mod harness;
#[cfg(kani)]
mod mask_harness;
