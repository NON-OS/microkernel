#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Write the README and `.generated` marker of each generated extraction family.

  tools/extraction/family_readme.py [--check]

A family is a directory of crates one generator writes: extraction/module
(module_crate.py), extraction/tree (closure_crate.py) and extraction/sweep
(sweep.py). Each gets one README.md, stating the generator, the command
that adds a crate, the drift check, and which refinement modules prove
things about which crates, and one `.generated` marker naming the
generator, which tools/doc_audit reads (tools/doc_audit/README.md). The
generators call `write` after they add a crate; --check fails when a
committed README differs from what this writes.
"""

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
EXT = ROOT / 'verification/extraction'
LEAN = EXT / 'lean'

FAMILIES = {
    'module': {
        'generator': 'tools/extraction/module_crate.py',
        'what': 'one crate per kernel file, extracting every function of the file and the '
                'modules it refers to, started at the module itself',
        'add': 'python3 tools/extraction/module_crate.py src/PATH/FILE.rs',
        'check': 'python3 tools/extraction/module_crate.py --check',
        'list': 'verification/extraction/modules.json',
    },
    'tree': {
        'generator': 'tools/extraction/closure_crate.py',
        'what': "one crate per kernel file, with the modules it refers to placed at their "
                "kernel paths, and the functions of the file forwarded from the crate root",
        'add': 'python3 tools/extraction/closure_crate.py src/PATH/FILE.rs NAME',
        'check': 'python3 tools/extraction/regen.py',
        'list': 'verification/extraction/crates.json',
    },
    'sweep': {
        'generator': 'tools/extraction/sweep.py',
        'what': "one crate per kernel file that names nothing else in the kernel, mirroring "
                "the file and forwarding its functions from the crate root",
        'add': 'python3 tools/extraction/sweep.py src/PATH/FILE.rs ...',
        'check': 'python3 tools/extraction/regen.py',
        'list': 'verification/extraction/crates.json',
    },
}


def importers():
    """Each imported module name, to the refinement modules importing it."""
    out = {}
    for f in sorted((LEAN / 'NonosExtraction').glob('*Refinement*.lean')):
        for m in re.findall(r'^import ([\w.]+)', f.read_text(errors='replace'), re.M):
            out.setdefault(m, set()).add(f.stem)
    return out


def source_of(crate_dir):
    """The kernel file a generated crate extracts, from its lib.rs comment."""
    lib = crate_dir / 'src/lib.rs'
    if not lib.exists():
        return None
    text = lib.read_text(errors='replace')
    m = re.search(r'`((?:src|userland)/[^`\s]+)`', text)
    if m:
        return m.group(1)
    m = re.search(r'#\[path = "([^"]+)"\]', text)
    if m:
        return str((lib.parent / m.group(1)).resolve().relative_to(ROOT))
    return None


def rows(family):
    """(crate, kernel source, Lean module, proving modules), one per crate."""
    imp = importers()
    out = []
    if family == 'module':
        import module_crate  # noqa: E402, the naming of the generator
        for source in json.loads((EXT / 'modules.json').read_text())['modules']:
            _, name, lean = module_crate.names(source)
            mod = 'NonosExtraction.' + lean
            by = sorted(set().union(*[v for k, v in imp.items() if k == mod or k.startswith(mod + '.')]))
            out.append((name, source, mod, by))
        return out
    crates = json.loads((EXT / 'crates.json').read_text())
    crates = crates['crates'] if isinstance(crates, dict) else crates
    for c in crates:
        if not c['dir'].startswith('verification/extraction/%s/' % family):
            continue
        split = c.get('split', False)
        mod = c['lean'] if split else 'NonosExtraction.' + c['lean']
        by = sorted(set().union(*[v for k, v in imp.items() if k == mod or k.startswith(mod + '.')]))
        out.append((c['name'], source_of(ROOT / c['dir']), mod, by))
    return out


def readme(family):
    f = FAMILIES[family]
    rs = rows(family)
    proved = [r for r in rs if r[3]]
    lines = [
        '# `%s`: generated extraction crates' % family,
        '',
        'Generated: do not edit. `%s` writes every crate here: %s. Each includes the '
        'kernel source by `#[path]`, so Charon reads the MIR rustc compiles for the kernel, '
        'and Aeneas writes the Lean beside the proofs in `verification/extraction/lean`.' % (f['generator'], f['what']),
        '',
        '| | |',
        '|---|---|',
        '| Crates | %d, listed in `%s` |' % (len(rs), f['list']),
        '| With a refinement theorem | %d |' % len(proved),
        '| Add a crate | `%s` |' % f['add'],
        '| Drift check | `%s` |' % f['check'],
        '| This page | `python3 tools/extraction/family_readme.py` |',
        '',
        'The drift check rebuilds each crate and fails when its Lean differs from the '
        'committed Lean: a kernel change that alters extracted code is looked at before '
        'the proofs are trusted again. A crate with no theorem below is held to that '
        'check alone.',
        '',
        '## Proved',
        '',
        '| Crate | Kernel source | Lean | Proved in |',
        '|---|---|---|---|',
    ]
    for name, src, mod, by in proved:
        lines.append('| `%s` | `%s` | `%s` | %s |' % (name, src or '?', mod, ', '.join('`%s`' % b for b in by)))
    return '\n'.join(lines) + '\n'


def write(family):
    d = EXT / family
    (d / 'README.md').write_text(readme(family))
    (d / '.generated').write_text(FAMILIES[family]['generator'] + '\n')


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.split('\n', 1)[0])
    ap.add_argument('--check', action='store_true', help='fail when a committed README differs')
    a = ap.parse_args(argv)
    bad = 0
    for family in FAMILIES:
        d = EXT / family
        if a.check:
            ok = (d / 'README.md').exists() and (d / 'README.md').read_text() == readme(family) \
                and (d / '.generated').exists() \
                and (d / '.generated').read_text() == FAMILIES[family]['generator'] + '\n'
            print('%s  %s' % ('ok  ' if ok else 'FAIL', family))
            bad += not ok
        else:
            write(family)
            print('wrote %s' % family)
    return 1 if bad else 0


if __name__ == '__main__':
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    sys.exit(main(sys.argv[1:]))
