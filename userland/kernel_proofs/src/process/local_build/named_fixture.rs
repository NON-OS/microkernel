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

//! The callers, words and packs the tests of the named start
//! (named_rule_tests.rs, named_tree_tests.rs, tool_route) run the rule over:
//! go-test and cc-test carry a pack each, rustc-test none. Each caller is
//! held to run 3 of its tree, and asks a root below its child tree.

use crate::security::local_build::named_pack::{Image, Pack};
use crate::security::local_build::named_rule::{Asked, Caller};
use crate::security::local_build::named_word::{Word, NAMED_FORM, NAME_MAX};
use crate::security::local_build::start_rule::{StartedBy, LOCAL_SIGN, PROCESS_SPAWN};
use crate::security::local_build::tool_trees::{tree_of, ToolTree};

pub(crate) const BOTH: u64 = LOCAL_SIGN | PROCESS_SPAWN;
const GO_IMAGES: [Image; 3] = [
    Image { name: "compile", bytes: b"\x7fELF compile" },
    Image { name: "asm", bytes: b"\x7fELF asm" },
    Image { name: "link", bytes: b"\x7fELF link" },
];
const CC_IMAGES: [Image; 1] = [Image { name: "lld", bytes: b"\x7fELF lld" }];

/// The length of the root each caller asks (`kid`), on every tree.
pub(crate) const KID_LEN: u32 = 37;

/// A well-formed named word for a name of 7 bytes, `compile`, and one
/// with a name past `NAME_MAX`.
pub(crate) const GOOD: Word =
    Word { reserved: NAMED_FORM, cert_len: 0, manifest_len: KID_LEN, trailer_len: 0, elf_len: 7 };
pub(crate) const BAD: Word = Word { elf_len: NAME_MAX + 1, ..GOOD };

/// The well-formed word for `name`: its length in the elf field.
pub(crate) fn word(name: &[u8]) -> Word {
    Word { elf_len: name.len() as u32, ..GOOD }
}

/// The run root of a caller of `tool`: `run_root(tree, 0xab, 3)`.
pub(crate) fn run(tool: &str) -> &'static str {
    match tool {
        "go-test" => "/tmp/go/00000000000000ab.3",
        "cc-test" => "/tmp/cc/00000000000000ab.3",
        _ => "/tmp/rustc/00000000000000ab.3",
    }
}

/// A root below the child tree of the run of `tool`, `KID_LEN` bytes.
pub(crate) fn kid(tool: &str) -> &'static str {
    match tool {
        "go-test" => "/tmp/go/00000000000000ab.3/child/kkkk",
        "cc-test" => "/tmp/cc/00000000000000ab.3/child/kkkk",
        _ => "/tmp/rustc/00000000000000ab.3/child/k",
    }
}

/// A caller of `tool` asking `name`, its child rooted at `kid(tool)`.
pub(crate) fn ask<'a>(tool: &str, name: &'a [u8]) -> Asked<'a> {
    Asked { root: kid(tool).as_bytes(), name }
}

pub(crate) fn tree(tool: &str) -> &'static ToolTree {
    tree_of(&format!("systems.nonos.tool.{tool}")).expect("a tool tree")
}

pub(crate) fn packs() -> [Pack; 2] {
    [
        Pack { tree: tree("go-test"), images: &GO_IMAGES },
        Pack { tree: tree("cc-test"), images: &CC_IMAGES },
    ]
}

/// A rooted tool of `tool` a caller started, holding both bits.
pub(crate) fn admitted(tool: &str) -> Caller<'static> {
    let by = Some(StartedBy::Caller);
    let (tree, root) = (Some(tree(tool)), Some(run(tool)));
    Caller { rooted: true, tool: true, started_by: by, caps: BOTH, tree, root }
}

/// Every caller of the go tree the start rule refuses the tool form.
pub(crate) fn refused() -> Vec<Caller<'static>> {
    let mut out = Vec::new();
    for (rooted, tool) in [(false, false), (false, true), (true, false), (true, true)] {
        for by in [None, Some(StartedBy::Caller), Some(StartedBy::Kernel)] {
            for caps in [0, LOCAL_SIGN, PROCESS_SPAWN, BOTH, !LOCAL_SIGN, !PROCESS_SPAWN] {
                if rooted && tool && by == Some(StartedBy::Caller) && caps & BOTH == BOTH {
                    continue;
                }
                out.push(Caller {
                    rooted,
                    tool,
                    started_by: by,
                    caps,
                    tree: Some(tree("go-test")),
                    root: Some(run("go-test")),
                });
            }
        }
    }
    assert_eq!(out.len(), 4 * 3 * 6 - 1, "all but the one admitted row");
    out
}
