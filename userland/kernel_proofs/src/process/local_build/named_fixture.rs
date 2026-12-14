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
//! (named_rule_tests.rs, named_tree_tests.rs) run the rule over: go-test and
//! cc-test carry a pack each, rustc-test none.

use crate::security::local_build::named_pack::{Image, Pack};
use crate::security::local_build::named_rule::Caller;
use crate::security::local_build::named_word::{Word, NAMED_FORM, NAME_MAX};
use crate::security::local_build::start_rule::{StartedBy, LOCAL_SIGN, PROCESS_SPAWN};
use crate::security::local_build::tool_trees::{tree_of, ToolTree};

pub(super) const BOTH: u64 = LOCAL_SIGN | PROCESS_SPAWN;
const GO_IMAGES: [Image; 3] = [
    Image { name: "compile", bytes: b"\x7fELF compile" },
    Image { name: "asm", bytes: b"\x7fELF asm" },
    Image { name: "link", bytes: b"\x7fELF link" },
];
const CC_IMAGES: [Image; 1] = [Image { name: "lld", bytes: b"\x7fELF lld" }];

/// A well-formed named word for a name of 7 bytes, `compile`, and one
/// with a name past `NAME_MAX`.
pub(super) const GOOD: Word =
    Word { reserved: NAMED_FORM, cert_len: 0, manifest_len: 9, trailer_len: 0, elf_len: 7 };
pub(super) const BAD: Word = Word { elf_len: NAME_MAX + 1, ..GOOD };

/// The well-formed word for `name`: its length in the elf field.
pub(super) fn word(name: &[u8]) -> Word {
    Word { elf_len: name.len() as u32, ..GOOD }
}

pub(super) fn tree(tool: &str) -> &'static ToolTree {
    tree_of(&format!("systems.nonos.tool.{tool}")).expect("a tool tree")
}

pub(super) fn packs() -> [Pack; 2] {
    [
        Pack { tree: tree("go-test"), images: &GO_IMAGES },
        Pack { tree: tree("cc-test"), images: &CC_IMAGES },
    ]
}

/// A rooted tool of `tool` a caller started, holding both bits.
pub(super) fn admitted(tool: &str) -> Caller<'static> {
    let by = Some(StartedBy::Caller);
    Caller { rooted: true, tool: true, started_by: by, caps: BOTH, tree: Some(tree(tool)) }
}

/// Every caller of the go tree the start rule refuses the tool form.
pub(super) fn refused() -> Vec<Caller<'static>> {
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
                });
            }
        }
    }
    assert_eq!(out.len(), 4 * 3 * 6 - 1, "all but the one admitted row");
    out
}
