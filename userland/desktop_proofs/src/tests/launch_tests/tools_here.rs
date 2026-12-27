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

//! The tools the kernel says this image carries, and what the Launchpad and
//! launch by name do with them: a tool tile only for a tool named there, and
//! every tile when no word said which.

use crate::tool_apps::TOOL_APPS;
use crate::tools_here::{ToolsHere, PREFIX};

#[test]
fn the_word_names_the_tools_and_nothing_else() {
    let here = ToolsHere::from_args(b"tools=tool.grex,tool.cpython\0");
    assert_eq!(here, ToolsHere::Named(vec![b"tool.grex".to_vec(), b"tool.cpython".to_vec()]));
    assert!(here.has(b"tool.grex") && here.has(b"tool.cpython"));
    assert!(!here.has(b"tool.pastel") && !here.has(b"tool.gre"));
}

#[test]
fn no_word_shows_every_tool_and_an_empty_list_shows_none() {
    for args in [&b""[..], b"\0", b"other=1\0"] {
        let here = ToolsHere::from_args(args);
        assert_eq!(here, ToolsHere::Unsaid);
        assert!(TOOL_APPS.iter().all(|t| here.has(t.service)));
    }
    let none = ToolsHere::from_args(b"tools=\0");
    assert_eq!(none, ToolsHere::Named(vec![]));
    assert!(TOOL_APPS.iter().all(|t| !none.has(t.service)));
}

#[test]
fn the_word_is_found_among_others() {
    let here = ToolsHere::from_args(b"first\0tools=tool.huniq\0last\0");
    assert!(here.has(b"tool.huniq") && !here.has(b"tool.grex"));
}

/// The kernel says the word the shell reads, at the spawn of the shell, from
/// the tools it embeds; the shell reads it at start and asks it before it
/// shows or launches a tool.
#[test]
fn the_kernel_says_the_word_and_the_shell_asks_it_everywhere_a_tool_shows() {
    let spawn = include_str!("../../../../../src/userspace/capsule_desktop_shell/spawn.rs");
    assert!(spawn.contains("spawn_verified_with_argv(&spec, &trust_anchor, None, tools_word())"));
    assert!(spawn.contains("embedded_names()"));
    assert!(spawn.contains(&format!("String::from(\"{}\")", core::str::from_utf8(PREFIX).unwrap())));
    let finish = include_str!("../../../../capsule_desktop_shell/src/setup/prime/run/finish.rs");
    assert!(finish
        .contains("ctx.tools_here = crate::state::tools_here::ToolsHere::from_args(&own_args());"));
    for (file, asked) in [
        (
            include_str!("../../../../capsule_desktop_shell/src/render/launchpad/view.rs"),
            "tools_here.has(TOOL_APPS[k].service)",
        ),
        (
            include_str!(
                "../../../../capsule_desktop_shell/src/server/handlers/launch_by_name/entries.rs"
            ),
            "tools_here.has(t.service)",
        ),
        (
            include_str!(
                "../../../../capsule_desktop_shell/src/server/handlers/launch_by_name/launch.rs"
            ),
            "here.has(t.service)",
        ),
    ] {
        assert!(file.contains(asked), "{asked}");
    }
}
