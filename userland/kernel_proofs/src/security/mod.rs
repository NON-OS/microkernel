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

//! The attestation registry, as the kernel runs it.
//!
//! Included from its own `mod.rs`, so the table, the ordering, the fold and
//! the receipt bytes are the files of the kernel with their real module shape.
//! `attest_receipt` proves the half of the reader against a fold restated in the
//! test; this proves the half of the kernel against the code of the kernel.

/// The one kernel type the registry names that cannot come along: the real
/// `Authority` drags in the developer-root table. Only the enum is restated.
pub mod dev_roots;

#[path = "../../../../src/security/attest_registry/mod.rs"]
pub mod attest_registry;

/// The start rule of every start and the reader of a file root
/// (src/security/local_build/start_rule.rs, src/process/core/pcb_hold.rs).
pub mod local_build;

/// The rules of the local-build tier (src/security/local_build/rules.rs).
pub mod local_build_rules;

/// The tool trees of the kernel and the signed peer list of a tool program
/// (src/security/local_build/tool_trees.rs, tool_peers.rs).
pub mod local_build_tools;

/// The workbench rule at the path the kernel names it
/// (src/security/workbench/rule), which sign_mask.rs reads.
pub use crate::workbench_rule as workbench;

/// Release roots: who may be asked for one, their table and their kept
/// list (src/security/dev_roots).
pub mod release_roots;

// The two generators the CryptoRandom handler draws from, over the host
// own random source.
#[cfg(test)]
pub mod crypto;
#[cfg(test)]
pub mod entropy_capsule;
