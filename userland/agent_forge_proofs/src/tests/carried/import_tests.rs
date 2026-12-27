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

//! A coder asked for its files whole that leaves out a Python file a sealed
//! test imports, by `from`, by `import`, by `import ... as` in a test or
//! as a name of its package, is given back the copy it was shown; a file
//! no sealed test imports is not (45-message-board, attempt six of a run,
//! wrote only the server, and the tests could not import board.client).

use std::fs;

use agent_forge::agents::WHOLE;
use agent_forge::forge::{run_project, Order};
use agent_forge::purse::HostKeyring;
use agent_forge::tree::Tree;

use crate::project::{config, APPROVE, KEY};
use crate::scratch::Scratch;
use crate::script::Script;

const SEALED: &str = "tests/sealed/test_pair.py";
const TEST: &str = "from os import path\nfrom pair.one import one\nimport pair.two\n\
                    from pair.four import four\n\
                    from pair import (five as fv, one as first)\n\n\
                    def test_pair():\n    import pair.three as three\n\n    \
                    assert first.one() + pair.two.two() + three.three() + four() + fv.five() == 15\n";
const PLAN: &str =
    "task pair the pair package\nwrites pair src\nproves pair tests/sealed/test_pair.py\n";
/// Six files, the fourth module wrong.
const FIRST: &str = "FILE: src/pair/one.py\n```\ndef one():\n    return 1\n```\n\
    FILE: src/pair/two.py\n```\ndef two():\n    return 2\n```\n\
    FILE: src/pair/three.py\n```\ndef three():\n    return 3\n```\n\
    FILE: src/pair/four.py\n```\ndef four():\n    return 0\n```\n\
    FILE: src/pair/five.py\n```\ndef five():\n    return 5\n```\n\
    FILE: src/pair/path.py\n```\nX = 1\n```\n";
/// The fourth module mended, and nothing else.
const SECOND: &str = "FILE: src/pair/four.py\n```\ndef four():\n    return 4\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_file_a_sealed_test_imports_is_carried_into_a_whole_answer() {
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("coder", FIRST)
        .answer("coder", SECOND)
        .answer("reviewer", APPROVE);
    let s = Scratch::new("carried-import");
    let seals = vec![(SEALED.to_string(), TEST.to_string())];
    let base = Tree::default();
    let order =
        Order { project: "pair", prompt: "a pair", seals: &seals, approver: KEY, base: &base };
    let (cfg, mut keys) = (config(false), HostKeyring::default());
    let outcome = run_project(&mut engine, &mut keys, &cfg, &s.path().join("run"), &order);
    assert!(engine.shown("coder")[1].contains(WHOLE));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped, "the imported files are carried");
    let tree = s.path().join("run/package/tree/src/pair");
    for (name, n) in [("one", 1), ("two", 2), ("three", 3), ("five", 5)] {
        let text = fs::read_to_string(tree.join(format!("{name}.py"))).unwrap_or_default();
        assert_eq!(text, format!("def {name}():\n    return {n}\n"), "imported, so carried");
    }
    assert!(!tree.join("path.py").exists(), "the path imported is that of os");
}
