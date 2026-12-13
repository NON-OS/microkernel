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

//! The names the manifest declares of a loaded capsule, held to the image
//! reservation and to the namespace of its publisher before anything is spawned
//! The manifest is the one the spawn then verifies, byte for byte,
//! so a refusal here rests on what the signature will cover.

use super::super::error::LoadError;
use super::baked_apps::{APPS, DEV_APPS};
use super::baked_names::{CORE, FAMILIES};
use super::name_rule::admit_loaded;
use crate::kernel_core::process_spawn::capsule_spawn::runner::{classify_tier, Tier};
use crate::security::local_build::tool_trees::is_tool_name;

/// Refused when either endpoint names what this capsule may not hold. The
/// names of a tool tree are refused first, on every build and to every
/// namespace, that of the tool included: an unrooted copy of a tool would
/// otherwise hold the endpoint the registered tool needs (ADR 0006, T1).
pub(super) fn check(service: &str, reply: &str, namespace: &str) -> Result<(), LoadError> {
    if is_tool_name(service) || is_tool_name(reply) {
        let line = alloc::format!("[CAP-DENY] names: child={service} holds a name of a tool tree");
        crate::sys::serial::println(line.as_bytes());
        return Err(LoadError::ReservedName);
    }
    let publisher = matches!(classify_tier(namespace), Tier::Publisher);
    let baked: [&[(&str, &str)]; 3] = [CORE, APPS, DEV_APPS];
    for (name, is_reply) in [(service, false), (reply, true)] {
        admit_loaded(name, is_reply, namespace, publisher, &baked, FAMILIES)
            .map_err(|_| LoadError::ReservedName)?;
    }
    Ok(())
}
