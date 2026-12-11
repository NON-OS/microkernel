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
"""Every library call the extraction defines by hand is stated in ASSUMPTIONS.md.

A `FunsExternal.lean` fills in, by its documented behaviour, a Rust library
function Aeneas has no model for. Such a definition adds no axiom, so the
axiom profile never shows it, yet a theorem is only as good as it. The
register names each: the file it lives in and the function, in code spans.
This lists every `@[rust_fun]` definition under the extraction and reports
those the register does not name.

    python3 tools/ratchets/stated_externals.py [--root .]
"""

import argparse
import re
import sys
from pathlib import Path

RUST_FUN = re.compile(r'@\[rust_fun\s+"([^"]+)"\s*\]')


def short(path):
    """The name of the function: `core::num::{u64}::div_ceil` is `div_ceil`."""
    return re.sub(r'\{[^{}]*\}', '', path).rstrip(':').split('::')[-1]


def defined(root):
    """(crate, file, function) for every hand-made definition."""
    out = []
    for f in sorted((root / 'verification/extraction/lean').glob('*/FunsExternal.lean')):
        for name in RUST_FUN.findall(f.read_text()):
            out.append((f.parent.name, f'{f.parent.name}/FunsExternal.lean', name))
    return out


def register_text(root, register):
    """The register: ASSUMPTIONS.md and the topic pages in assumptions/ beside it."""
    page = root / register
    parts = [page] + sorted((page.parent / 'assumptions').glob('*.md'))
    return '\n'.join(p.read_text() for p in parts if p.exists())


def unstated(root, register_text):
    spans = set(re.findall(r'`([^`]+)`', register_text))
    named = lambda fn: any(fn == s or s.endswith('::' + fn) for s in spans)
    return [(c, f, n) for c, f, n in defined(root)
            if f not in spans or not named(short(n))]


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n', 1)[0])
    ap.add_argument('--root', default='.')
    args = ap.parse_args()
    root = Path(args.root)
    register = register_text(root, 'verification/extraction/ASSUMPTIONS.md')
    missing = unstated(root, register)
    print('hand-made definitions  %3d, unstated %d' % (len(defined(root)), len(missing)))
    for crate, f, name in missing:
        print(f'  {f}: {name} is not named in the register', file=sys.stderr)
    return 1 if missing else 0


if __name__ == '__main__':
    sys.exit(main())
