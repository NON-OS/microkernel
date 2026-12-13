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

//! What the forge reads of the Cargo.toml of a shipped tree: the name of its
//! package and whether any dependency table names a crate.

/// The head of the package table.
pub(super) const PACKAGE: &str = "[package]\n";

/// The first dependency table of `cargo` that names a crate.
pub(super) fn depends(cargo: &str) -> Option<String> {
    let mut table = String::new();
    for line in cargo.lines().map(str::trim) {
        if let Some(head) = line.strip_prefix('[') {
            table = head.trim_end_matches(']').to_string();
        } else if table.ends_with("dependencies") && !line.is_empty() && !line.starts_with('#') {
            return Some(table);
        }
    }
    None
}

/// The name `[package]` of `cargo` gives.
pub(super) fn package_name(cargo: &str) -> Option<&str> {
    let body = &cargo[cargo.find(PACKAGE)?..];
    let line = body.lines().map(str::trim).find(|l| l.starts_with("name"))?;
    line.split('"').nth(1)
}
