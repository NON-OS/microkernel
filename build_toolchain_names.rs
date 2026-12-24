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

//! The names a start table row may not take, and the tool trees it needs,
//! as the kernel sources hold them (ADR 0024, the table page). Read only
//! when the table has a row, so a tree with none pays nothing.

use std::path::Path;

#[path = "src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_names.rs"]
mod baked;

const TREES: &str = "src/security/local_build/tool_trees.rs";

// The sources of every embedded tool name and every spawn-site name: the
// tool capsules and the userspace services they start, the tool trees, the
// baked lists, and the list the app registry is generated from.
const SOURCES: &[&str] = &[
    "src/userspace",
    TREES,
    "src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_names.rs",
    "src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_apps.rs",
];
const APPS: &str = "userland/apps.list";

/// Each tool tree of the kernel: its service and its bundle.
pub(super) fn trees(tree: &Path) -> Vec<(String, Option<String>)> {
    let file = tree.join(TREES);
    println!("cargo:rerun-if-changed={}", file.display());
    let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{TREES}: {e}"));
    trees_in(&text).unwrap_or_else(|| panic!("{TREES}: a tree with no service or bundle"))
}

/// The service and bundle of each `ToolTree {` block of `text`, None when a
/// block lacks either line, so a tree the build cannot read stops it.
pub(super) fn trees_in(text: &str) -> Option<Vec<(String, Option<String>)>> {
    fn field<'a>(block: &'a str, key: &str) -> Option<&'a str> {
        block.lines().find_map(|l| l.trim().strip_prefix(key)).map(|v| v.trim_end_matches(','))
    }
    let blocks = text.split("    ToolTree {").skip(1).filter_map(|b| b.split("\n    },").next());
    blocks
        .map(|b| {
            let service = field(b, "service: ")?.strip_prefix('"')?.strip_suffix('"')?;
            let bundle = match field(b, "bundle: ")? {
                "None" => None,
                v => Some(v.strip_prefix("Some(\"")?.strip_suffix("\")")?.to_string()),
            };
            Some((service.to_string(), bundle))
        })
        .collect()
}

/// Every string literal of the sources that could be a name or namespace,
/// and the service and reply of each listed app. More than the names
/// taken, never fewer: a literal that names nothing refuses only a row
/// that would equal it.
pub(super) fn taken(tree: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for source in SOURCES {
        let path = tree.join(source);
        println!("cargo:rerun-if-changed={}", path.display());
        walk(&path, &mut out);
    }
    let apps = tree.join(APPS);
    println!("cargo:rerun-if-changed={}", apps.display());
    let list = std::fs::read_to_string(&apps).unwrap_or_else(|e| panic!("{APPS}: {e}"));
    for line in list.lines().filter(|l| !l.trim_start().starts_with('#')) {
        if let Some(slug) = line.split_whitespace().next() {
            out.push(format!("tool.{slug}"));
            out.push(format!("endpoint.tool.{slug}.reply"));
        }
    }
    out
}

/// The spawn-site names a load may not take, nor any name under one.
pub(super) fn families() -> Vec<&'static str> {
    let core = baked::CORE.iter().map(|(name, _)| *name);
    baked::FAMILIES.iter().copied().chain(core).collect()
}

fn walk(path: &Path, out: &mut Vec<String>) {
    if path.is_dir() {
        let entries = std::fs::read_dir(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for entry in entries {
            let entry = entry.unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            walk(&entry.path(), out);
        }
    } else if path.extension().is_some_and(|x| x == "rs") {
        let text =
            std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        out.extend(literals(&text));
    }
}

/// The text between each pair of quotes of each line that is a name in
/// form: lowercase letters, digits, `.`, `-` and `_`.
pub(super) fn literals(text: &str) -> Vec<String> {
    let name = |s: &&str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-_".contains(&b))
    };
    let quoted = text.lines().flat_map(|l| l.split('"').skip(1).step_by(2));
    quoted.filter(name).map(str::to_string).collect()
}
