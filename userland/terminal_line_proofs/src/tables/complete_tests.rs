// NONOS Operating System (AGPL-3.0-or-later)
//! Nothing the shell runs is missing from the almanac: the street's book of
//! commands reads the `help <command>` table, so every name `help` lists by
//! group, and every tool, must have a row in it. A command added without
//! one fails here rather than going undiscoverable from the street.

use super::help_usage::table::USAGE;

fn documented(name: &str) -> bool {
    USAGE.iter().flat_map(|g| g.iter()).any(|(n, _, _)| *n == name.as_bytes())
}

/// The names in help's group rows, read from the table `help` prints.
fn grouped() -> Vec<String> {
    let src = include_str!("../../../capsule_terminal/src/command/builtin/help_layout.rs");
    let from = src.find("pub const GROUPS:").unwrap();
    let groups = &src[from..from + src[from..].find("];").unwrap()];
    let quoted: Vec<&str> = groups.split('"').skip(1).step_by(2).collect();
    quoted.chunks(2).flat_map(|row| row[1].split_whitespace()).map(String::from).collect()
}

#[test]
fn every_name_help_lists_has_a_row() {
    let names = grouped();
    assert!(names.len() >= 40, "parsed {} names from help's groups", names.len());
    for name in names {
        assert!(documented(&name), "help lists {name} and the almanac would not");
    }
}

#[test]
fn every_tool_has_a_row() {
    for (tool, _) in crate::help_rows::tool_table() {
        let name = String::from_utf8_lossy(&tool).into_owned();
        assert!(documented(&name), "{name} is a tool and the almanac would not list it");
    }
}
