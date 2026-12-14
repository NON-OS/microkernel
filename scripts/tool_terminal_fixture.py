#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""check_tool_terminal self-test: a clean copy of the tree passes; each way a
scripted Terminal could meet a tool feature, and each way a handed line
could name a tool of a tool tree, is caught."""

import json
import shutil
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILES = ["Cargo.toml", "tools/nix/capsules.json", "tools/nix/config.nix", "userland/apps.list",
         "src/security/local_build/tool_trees.rs"]
TREES = ["mk", "userland/capsule_terminal/src", "userland/capsule_desktop_shell/src"]
MK = "mk/20-build.mk"
SHELL = "userland/capsule_desktop_shell/src"
TERM = "userland/capsule_terminal/src"
PAIRED = ("\nnonos-mk-scripted-tool:\n\t@$(MAKE) -B terminal_CARGO_FEATURES={} nonos-mk-terminal-sign\n"
          "\t$(call nonos_kernel_build,dev,{})\n")


def tree(tmp: Path) -> Path:
    for f in FILES:
        (tmp / f).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / f, tmp / f)
    for d in TREES:
        shutil.copytree(ROOT / d, tmp / d)
    return tmp


def edit(tmp: Path, f: str, old: str, new: str):
    s = (tmp / f).read_text()
    assert old in s, (f, old)
    (tmp / f).write_text(s.replace(old, new, 1))


def add(tmp: Path, f: str, text: str):
    (tmp / f).write_text((tmp / f).read_text() + text if (tmp / f).exists() else text)


def terminal_on(tmp: Path, feature: str):
    entries = json.loads((p := tmp / "tools/nix/capsules.json").read_text())
    next(e for e in entries if e["slug"] == "terminal")["cargo_features"] = feature
    p.write_text(json.dumps(entries))


MUTANTS = {
    "make headless beside cc-test": lambda t: add(t, MK, PAIRED.format(
        "agentproof-headless", "nonos-capsule-cc-test")),
    "make autorun beside rustc-test": lambda t: add(t, MK, PAIRED.format(
        "nonos-autorun-selftest", "microkernel-core,nonos-capsule-rustc-test")),
    "make headless beside go-test": lambda t: add(t, MK, PAIRED.format(
        "agentproof-headless", "nonos-capsule-go-test")),
    "the smoketest profile gains a tool": lambda t: edit(
        t, "Cargo.toml", 'microkernel-terminal-smoketest = [\n',
        'microkernel-terminal-smoketest = [\n  "nonos-capsule-cc-test",\n'),
    "capsules.json headless": lambda t: terminal_on(t, "agentproof-headless"),
    "capsules.json autorun": lambda t: terminal_on(t, "nonos-autorun-selftest"),
    "config.nix without the assert": lambda t: edit(
        t, "tools/nix/config.nix", '"nonos-capsule-rustc-test" "nonos-capsule-go-test" ]))',
        '"nonos-capsule-rustc-test" ]))'),
    "a tool tile for cc-test": lambda t: edit(
        t, f"{SHELL}/state/tool_apps.rs", 'label: b"grex", service: b"tool.grex"',
        'label: b"grex", service: b"tool.cc-test"'),
    "RUNS_BARE runs rustc-test": lambda t: edit(
        t, f"{SHELL}/state/open_arg/command.rs", '[&[u8]; 1] = [b"pastel"]', '[&[u8]; 2] = [b"pastel", b"rustc-test"]'),
    "linux_command runs cc-test": lambda t: edit(
        t, f"{SHELL}/state/open_arg/linux.rs", 'line.push_str("linux ");', 'line.push_str("cc-test ");'),
    "store_start runs rustc-test": lambda t: edit(
        t, f"{TERM}/term/terminal/store_start.rs", "nonos dev run {name}", "rustc-test {name}"),
    "store_start hands a second line": lambda t: edit(
        t, f"{TERM}/term/terminal/store_start.rs", "let home =", 'let _x = format!("cc-test");\n            let home ='),
    "apps.list names cc-test": lambda t: add(t, "userland/apps.list", "cc-test cc-test 5300 5301\n"),
    "a new shell writer": lambda t: add(t, f"{SHELL}/server/handlers/run_tool.rs",
                                        'fn f(c: &mut Context) { hand_command(c, String::from("run:cc-test")); }\n'),
    "a new Terminal writer": lambda t: add(t, f"{TERM}/term/terminal/tool_line.rs",
                                           'fn f(t: &mut Terminal) { t.place_handed(Handed::Run(b"cc-test")); }\n'),
    "a new run: line": lambda t: add(t, f"{SHELL}/state/open_arg/tool_run.rs",
                                     'fn f(l: &mut String) { l.push_str(RUN); l.push_str("cc-test"); }\n'),
    "no tool tree read": lambda t: edit(t, "src/security/local_build/tool_trees.rs",
                                        'service: "tool.cc-test"', 'service: "cc-test"'),
}


def self_test(problems) -> int:
    bad = 0
    with tempfile.TemporaryDirectory() as d:
        if found := problems(tree(Path(d))):
            print(f"tool-terminal self-test: the clean tree is refused: {found}")
            bad += 1
    for name, mutate in MUTANTS.items():
        with tempfile.TemporaryDirectory() as d:
            mutate(t := tree(Path(d)))
            found = problems(t)
            print(f"tool-terminal self-test: {name}: {found[0] if found else 'ESCAPED'}")
            caught = bool(found)
            bad += not caught
    return 1 if bad else 0
