# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the seal would refuse at its end, known from the checkout before the
build begins: tools/nonos-test-image asks these first and stops with the
reason the seal gives.

  - a pack or a toolchain whose name has no budget (tools/nonos_toolchain
    src/budget.rs: a name with no budget is never packed)
  - a pack whose pinned bytes (store-sizes.txt) pass its budget, and the
    tree of a toolchain, as laid, past its budget: a bundle holds its files
    and more, so bytes past the budget are a refusal for certain

The store bound and the pins of the app images on the stick are judged
before the build already (sizes.py, nonos_dev_image/medium.py)."""

import os
import re
from pathlib import Path

from nonos_seal import test_region

BUDGET_RS = "tools/nonos_toolchain/src/budget.rs"
IMAGE_NIX = "tools/nix/image.nix"
MIB = 1 << 20
# The groups of a development image that hold test runner packs: <t>_test,
# taken when nonos-capsule-<t>-test is on (groupsOf, tools/nix/image.nix).
TEST_GROUPS = re.compile(r'lib\.optional \(dev && on "nonos-capsule-\$\{t\}-test"\) "\$\{t\}_test"\) \[([^\]]*)\]')


def test_groups(nix_text):
    """The <t> of every test runner group image.nix takes."""
    m = TEST_GROUPS.search(nix_text)
    if not m:
        raise ValueError(f"{IMAGE_NIX}: no list of the test runner groups (groupsOf)")
    return re.findall(r'"([a-z0-9]+)"', m.group(1))


def region_of(store_json, nix_text, args):
    """The region paths of the image `args` builds: those of the test runner
    groups whose feature it turns on, as image.nix takes them."""
    on = {args[i + 1] for i, w in enumerate(args) if w == "--with-feature" and i + 1 < len(args)}
    out = []
    for t in test_groups(nix_text):
        if f"nonos-capsule-{t}-test" in on:
            out += [e["path"] for e in store_json.get(f"{t}_test", []) if e["path"].startswith(test_region.PREFIX)]
    return sorted(out)


def budgets(text):
    """{name: bytes} of the BUDGETS table of budget.rs."""
    table = re.search(r"pub const BUDGETS: \[\(&str, u64\); \d+\] = \[(.*?)\];", text, re.S)
    if not table:
        raise ValueError(f"{BUDGET_RS}: no BUDGETS table")
    out = {}
    for name, mib in re.findall(r'\("([a-z0-9-]+)",\s*(\d+)\s*\*\s*MIB\)', table.group(1)):
        out[name] = int(mib) * MIB
    return out


def given(args):
    """[(name, tree)] of the --toolchain NAME=TREE[,PART...] words of `args`."""
    out = []
    for i, w in enumerate(args):
        if w == "--toolchain" and i + 1 < len(args):
            name, _, rest = args[i + 1].partition("=")
            out.append((name, rest.split(",")[0]))
    return out


def packs(region, pinned):
    """[(name, bytes or None)] of the region paths, with the bytes
    store-sizes.txt pins for each."""
    sizes = {p: s for s, p in pinned}
    return [(test_region.place(p)[0], sizes.get(p)) for p in region]


def tree_bytes(path):
    """The bytes of every file under `path`, or None when it is not there."""
    path = Path(path)
    if not path.is_dir():
        return None
    return sum(f.stat().st_size for f in path.rglob("*") if f.is_file() and not f.is_symlink())


def before(region, pinned, args, table):
    """The refusals known before anything is laid: names with no budget,
    pinned packs past their budget."""
    out = []
    laid, named = packs(region, pinned), given(args)
    for name, size in laid + [(n, None) for n, _ in named]:
        if name not in table:
            out.append(f"{name} has no budget in {BUDGET_RS}, and the seal packs no bundle without one")
        elif size is not None and size > table[name]:
            out.append(f"the pack of {name} is {size} bytes, past its budget of {table[name]} in {BUDGET_RS}")
    return out


def laid(root, args, table):
    """The trees of --toolchain, once laid, against their budgets."""
    out = []
    for name, tree in given(args):
        size = tree_bytes(os.path.join(root, tree))
        if size is None:
            out.append(f"the tree of {name}, {tree}, is not there to pack")
        elif name in table and size > table[name]:
            out.append(f"the tree of {name}, {tree}, holds {size} bytes, past its budget of {table[name]} "
                       f"in {BUDGET_RS}")
    return out
