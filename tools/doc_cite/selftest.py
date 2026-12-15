# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each form and each failure on a scratch tree."""
import os
import subprocess
import tempfile

from cites import page_cites, top_dirs
from check import problem, _lines
from fix import symbol_of, find, prose_names, link

CODE = "//! header\npub fn open_vault(x: u32) {}\nconst LIMIT: u32 = 4;\n"
PAGE = """# Page

`open_vault` checks it (`src/v.rs:2`), see [`src/v.rs:3`](../src/v.rs#L3 "LIMIT").
Moved: [`src/v.rs:3`](../src/v.rs#L3 "open_vault"), gone `src/w.rs:1`, long `src/v.rs:2-9`.
A [file](../src/v.rs) and `name.rs` and `src/v.rs`.

```
`src/w.rs:1` in a fence is not read
```
"""


def run():
    with tempfile.TemporaryDirectory() as root:
        os.makedirs(os.path.join(root, "src"))
        os.makedirs(os.path.join(root, "docs"))
        with open(os.path.join(root, "src/v.rs"), "w") as f:
            f.write(CODE)
        _lines.clear()
        cites = page_cites(root, "docs/p.md", PAGE, {"src", "docs"})
        got = [(c.form, c.path, c.first, c.symbol, problem(root, c)) for c in cites]
        want = [
            ("symbol", "src/v.rs", 3, "LIMIT", None),
            ("line", "src/v.rs", 2, None, None),
            ("symbol", "src/v.rs", 3, "open_vault", "`open_vault` is not on line 3"),
            ("line", "src/w.rs", 1, None, "no such file"),
            ("line", "src/v.rs", 2, None, "line 9 past the end (3 lines)"),
            ("file", "src/v.rs", None, None, None),
            ("file", "src/v.rs", None, None, None),
        ]
        assert sorted(got, key=str) == sorted(want, key=str), got
        fenced = (
            "````markdown\n"
            "```\n`src/w.rs:1`\n```\n"
            "~~~~\n`src/w.rs:2`\n~~~~\n"
            "````python\n`src/w.rs:3`\n"
            "`````\n`src/v.rs:2`\n"
        )
        outside = page_cites(root, "docs/p.md", fenced, {"src", "docs"})
        assert [(c.path, c.first) for c in outside] == [("src/v.rs", 2)]
        assert symbol_of("pub fn open_vault(x: u32) {}") == "open_vault"
        assert symbol_of("theorem step_safe : x = x := rfl") == "step_safe"
        assert find(CODE.split("\n"), "LIMIT", 1) == 3
        lines = PAGE.split("\n")
        line_cite = [c for c in cites if c.form == "line" and c.first == 2 and c.last == 2][0]
        assert prose_names(lines, line_cite)[0] == "open_vault"
        assert link(root, "docs/p.md", "src/v.rs", 2, 2, "open_vault") == '[`src/v.rs:2`](../src/v.rs#L2 "open_vault")'
        os.makedirs(os.path.join(root, "target/qemu"))
        with open(os.path.join(root, "target/qemu/serial.log"), "w") as f:
            f.write("boot\n")
        with open(os.path.join(root, "docs/p.md"), "w") as f:
            f.write(PAGE)
        subprocess.run(["git", "init", "-q", root], check=True)
        subprocess.run(["git", "add", "src", "docs/p.md"], cwd=root, check=True)
        assert top_dirs(root) == {"src", "docs"}, top_dirs(root)
        built = page_cites(root, "docs/p.md", "Log in `target/qemu/serial.log`.", top_dirs(root))
        assert built == [], built
        os.makedirs(os.path.join(root, "lib/crate/src"))
        with open(os.path.join(root, "lib/crate/src/only.rs"), "w") as f:
            f.write("fn a() {}\n")
        local = page_cites(root, "lib/crate/README.md", "In `src/only.rs` and `src/v.rs`.", {"src", "lib"})
        assert [c.path for c in local] == ["lib/crate/src/only.rs", "src/v.rs"], [c.path for c in local]
        assert [problem(root, c) for c in local] == [None, None]
    print("doc_cite: selftest ok")
    return 0
