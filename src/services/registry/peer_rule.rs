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

//! The rule of the signed IPC peer list of a capsule (INT-2026-001). Pure, so
//! kernel_proofs checks it by path.
//!
//! The manifest names the services a capsule may send to. An entry is a
//! service name, or `root.*` for the root and every name below it, the rule
//! the namespace of a certificate glob follows (nonos_id_cert/schema/glob_match.rs).

/// Whether the list entry `entry` covers the service called `name`.
pub(crate) fn covers(entry: &str, name: &str) -> bool {
    match entry.strip_suffix(".*") {
        Some(prefix) => {
            name == prefix
                || (name.starts_with(prefix) && name.as_bytes().get(prefix.len()) == Some(&b'.'))
        }
        None => entry == name,
    }
}

/// Whether a list admits a send to `name`.
pub(crate) fn admits<S: AsRef<str>>(list: &[S], name: &str) -> bool {
    list.iter().any(|e| covers(e.as_ref(), name))
}

/// Whether a manifest with no list (schema v3) may be spawned: only by a
/// development kernel. In production it would reach every service its
/// capabilities admit, which is what the list exists to stop.
pub(crate) const fn listless_admitted(development: bool) -> bool {
    development
}
