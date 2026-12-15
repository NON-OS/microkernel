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
"""Extract every function of one kernel file, whatever its signature.

mirror_crate.py and closure_crate.py reach a file functions through
forwarding wrappers, and they can only write a wrapper when every argument
and the result is a scalar or the owning type. A file whose functions take a
slice, a reference or another struct yields nothing, which left most of the
kernel out of reach. Charon does not need the wrappers: started at a module,
it translates the module items and everything they call. So this builds the
the module closure of the file exactly as closure_crate.py does, with no wrappers, and
starts Charon at the target module.

The kernel source is never copied: every file is included by #[path], so the
MIR Charon reads is the MIR rustc compiles for the kernel. A file that fails
any step leaves nothing behind.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import closure_crate as cc  # noqa: E402
import holes  # noqa: E402
import family_readme  # noqa: E402, rewrites the family README

ROOT = cc.ROOT
OUT = ROOT / 'verification/extraction/module'
LEANDIR = ROOT / 'verification/extraction/lean/NonosExtraction'
SHARED = LEANDIR / 'Std/External.lean'
# Files the shared library imports, whose definitions it supplies as well.
SHARED_PARTS = [LEANDIR / 'Std/Volatile.lean', LEANDIR / 'Std/VecOps.lean', LEANDIR / 'Std/NumOps.lean', LEANDIR / 'Std/TupleOps.lean']


def shared_names():
    """The external functions and types the shared library defines for real."""
    if not SHARED.exists():
        return set()
    text = '\n'.join(p.read_text() for p in [SHARED] + SHARED_PARTS if p.exists())
    return set(re.findall(r'^(?:@\[[^\]]*\]\s*)?(?:noncomputable )?(?:def|inductive|structure|abbrev)\s+([\w.]+)',
                          text, re.M))


def opaque_args():
    """`--opaque` for each kernel item every module crate leaves untranslated:
    the manifest `opaque` list, items whose bodies are outside what Aeneas
    translates and which the shared library defines instead."""
    items = json.loads(MANIFEST.read_text()).get('opaque', [])
    return [a for item in items for a in ('--opaque', 'crate::' + item)]


DECL = re.compile(r'^(?:@\[[^\]]*\]\s*\n?)?(?:noncomputable )?(?:axiom|def|inductive|structure)\s+([\w.]+)', re.M)


def strip_shared(text):
    """Drop from a generated Types or TypesExternal file every declaration of a
    core type the shared library defines, so the references of the module resolve to
    the one shared definition, and import the library when anything went.
    Returns the new text and the names dropped."""
    have = shared_names()
    head, sep, rest = text.partition('\n/--')
    if not sep:
        return text, []
    blocks = re.split(r'\n(?=/--)', '/--' + rest)
    keep, dropped = [], []
    for b in blocks:
        m = DECL.search(b)
        if m and m.group(1) in have:
            dropped.append(m.group(1))
            tail = b[b.find('\n\n', m.end()):] if '\n\n' in b[m.end():] else ''
            # keep whatever follows the declaration in its block, such as the
            # namespace closing line
            if tail.strip():
                keep.append(tail.lstrip('\n'))
        else:
            keep.append(b)
    if not dropped:
        return text, []
    if 'import NonosExtraction.Std.External' not in head:
        head = head.replace('import Aeneas\n', 'import Aeneas\nimport NonosExtraction.Std.External\n', 1)
    return head + '\n' + '\n'.join(keep), dropped


def external_file(template, module, excluded=False):
    """The template with every axiom the shared library defines removed, and
    the shared library imported in its place. With `excluded` (the module
    has an `exclude` list), the default-method copies Charon still lists for
    an excluded impl are dropped too: Aeneas cannot name them (`Could not
    find`), so nothing refers to them."""
    have = shared_names()
    head, _, rest = template.partition('\n/--')
    blocks = re.split(r'\n(?=/--)', '/--' + rest) if rest else []
    keep, dropped = [], []
    for b in blocks:
        m = re.search(r'^axiom\s+([\w.]+)', b, re.M)
        if excluded and re.search(r'^axiom\s*\n\s*sorry /- Could not find: ', b, re.M):
            continue
        if m and m.group(1) in have:
            dropped.append(m.group(1))
        else:
            keep.append(b)
    head = head.replace('-- This is a template file: rename it to "FunsExternal.lean" and fill the holes.\n',
                        '-- Generated by tools/extraction/module_crate.py from the Aeneas template. The\n'
                        '-- external functions NonosExtraction.Std.External defines are taken from it;\n'
                        '-- every axiom left below is a function nothing here models.\n')
    head = head.replace('import Aeneas\n', 'import Aeneas\nimport NonosExtraction.Std.External\n', 1)
    axioms = [re.search(r'^axiom\s+([\w.]+)', b, re.M).group(1) for b in keep
              if re.search(r'^axiom\s+([\w.]+)', b, re.M)]
    return head + ('\n' + '\n'.join(keep) if keep else '\n'), dropped, axioms
LICENSE = '// NONOS Operating System (AGPL-3.0-or-later)\n'


def names(source):
    comps = cc.module_of((ROOT / source).resolve())
    name = re.sub(r'[^a-z0-9_]', '_', '_'.join(comps).lower())
    lean = 'Mod' + ''.join(w.capitalize() for w in name.split('_') if w)
    return comps, name, lean


def build(source, max_files=200, keep=False, out=None, leandir=None, holes_pinned=False):
    """Return (info, None) on success or (None, reason). A module whose
    translation holds a `sorry` (a body Aeneas could not translate) is
    refused (holes.py), unless `holes_pinned`: the check of a module already
    listed, whose committed text the drift comparison holds it to."""
    target = (ROOT / source).resolve()
    comps, name, lean = names(source)
    cdir = (out or OUT) / name
    lean_path = (leandir or LEANDIR) / lean
    if cdir.exists() or lean_path.exists():
        return None, 'exists: %s' % name
    cc.DEPS.clear()
    nodes, info = cc.closure(target, max_files)
    if nodes is None:
        return None, 'closure: %s' % info
    # Items the manifest extracts with this file, into the same crate, so
    # proofs can relate them (the step of the capability core with its IPC):
    # each `path/to/file.rs::item` or a whole `path/to/file.rs`, and what it refers to.
    extra = [(e.split('::', 1) + [''])[:2] for e in with_files(source)]
    for e, _ in extra:
        more, why = cc.closure((ROOT / e).resolve(), max_files)
        if more is None:
            return None, 'closure of %s: %s' % (e, why)
        nodes.update(more)

    scratch = {}

    def fail(why):
        if 'dest' in scratch:
            shutil.rmtree(scratch['dest'], ignore_errors=True)
        if cdir.exists():
            shutil.rmtree(cdir)
        if lean_path.exists():
            shutil.rmtree(lean_path)
        return None, why

    (cdir / 'src').mkdir(parents=True)
    top = cc.write_tree(cdir, nodes)
    lib = (LICENSE + '//! Extraction root for `%s`: the module and the modules it refers to,\n'
           '//! each included from the kernel by #[path].\n\n#![no_std]\n'
           '#![allow(dead_code, unused_imports, unused_variables, unreachable_code)]\n\n'
           'extern crate alloc;\n\n' % source) + '\n\n'.join(top) + '\n'
    (cdir / 'src/lib.rs').write_text(lib)
    deps = '\n'.join(cc.SUPPORTED[d] for d in sorted(cc.DEPS))
    (cdir / 'Cargo.toml').write_text(
        '# NONOS Operating System\n# Extraction root for %s.\n[package]\n'
        'name = "nonos_m_%s"\nversion = "0.1.0"\nedition = "2021"\n\n[lib]\n'
        'path = "src/lib.rs"\n\n[dependencies]\n%s\n' % (source, name, deps))
    rc, out = cc.run(['cargo', 'check', '--quiet'], cdir)
    if rc != 0:
        errs = [l for l in out.splitlines() if l.startswith('error')][:1]
        return fail('cargo check: %s' % errs)
    start = 'crate::' + '::'.join(comps)
    starts = ['--start-from', start]
    for e, item in extra:
        starts += ['--start-from', 'crate::' + '::'.join(list(names(e)[0]) + [item][:bool(item)])]
    rc, out = cc.run(['charon', 'cargo', '--preset=aeneas'] + starts
                     + opaque_args() + exclude_args(source) + ['--dest-file', '%s.llbc' % name], cdir)
    if rc != 0:
        return fail('charon: %s' % out.strip().splitlines()[-1:])
    import tempfile
    # The output of Aeneas, private to this run: a fixed path would let two
    # runs, or those of another user, read each other half-written files.
    dest = Path(tempfile.mkdtemp(prefix='nonos-aeneas-%s-' % name))
    scratch['dest'] = dest
    rc, out = cc.run(['aeneas', '-backend', 'lean', '-split-files', '%s.llbc' % name,
                      '-dest', str(dest)], cdir)
    # Aeneas exits non-zero when it skips declarations it cannot translate
    # (some trait declarations) but still writes the rest. Keep that output:
    # anything missing makes the Lean build fail, and the axiom check rejects
    # any theorem that leans on a gap.
    if rc != 0 and 'Generated the partial file' not in out:
        return fail('aeneas: %s' % out.strip().splitlines()[-1:])
    funs = dest / 'Funs.lean'
    if not funs.exists():
        return fail('aeneas produced no Funs.lean')
    text = funs.read_text()
    defs = re.findall(r"Source: '[^']*%s'" % re.escape(source), text)
    if not defs:
        return fail('nothing from the target file was translated')
    hole = None if holes_pinned else holes.refusal('%s/Funs.lean' % lean, text)
    if hole:
        return fail(hole)
    lean_path.mkdir(parents=True)
    prefix = 'NonosExtraction.%s.' % lean
    def fix(t):
        return re.sub(r'^import \w+\.(Types|Funs|FunsExternal|TypesExternal)$', lambda m: 'import ' + prefix + m.group(1),
                      t, flags=re.M)
    for f in ('Types.lean', 'Funs.lean'):
        if (dest / f).exists():
            t = fix((dest / f).read_text())
            if f == 'Types.lean':
                t, _ = strip_shared(t)
            (lean_path / f).write_text(t)
    # Library types Aeneas does not model are declared opaque here. A theorem
    # that mentions one inherits that declaration as an axiom and is rejected.
    ttmpl = dest / 'TypesExternal_Template.lean'
    if ttmpl.exists():
        (lean_path / 'TypesExternal.lean').write_text(strip_shared(fix(ttmpl.read_text()))[0])
    axioms, dropped = [], []
    tmpl = dest / 'FunsExternal_Template.lean'
    if tmpl.exists():
        ext, dropped, axioms = external_file(fix(tmpl.read_text()), lean, bool(exclude_args(source)))
        (lean_path / 'FunsExternal.lean').write_text(ext)
    if (lean_path / 'Funs.lean').exists() and not tmpl.exists():
        t = (lean_path / 'Funs.lean').read_text()
        (lean_path / 'Funs.lean').write_text(re.sub(r'^import %sFunsExternal\n' % re.escape(prefix), '', t, flags=re.M))
    shutil.rmtree(dest, ignore_errors=True)
    if not keep:
        for p in cdir.glob('*.llbc'):
            p.unlink()
        shutil.rmtree(cdir / 'target', ignore_errors=True)
    return {'name': name, 'source': source, 'lean': lean, 'start': start,
            'dir': str(cdir.relative_to(ROOT)), 'target_defs': len(defs),
            'external_axioms': axioms, 'external_shared': dropped}, None


MANIFEST = ROOT / 'verification/extraction/modules.json'


def exclude_args(source):
    """`--exclude` for each item the manifest `exclude` map leaves out of
    `source` module: derived Debug and PartialEq impls whose bodies are
    outside what Aeneas translates and which no proof reads. Charon then
    translates nothing for them, so the module carries neither a body that
    is a hole nor an external declaration."""
    if not MANIFEST.exists():
        return []
    items = json.loads(MANIFEST.read_text()).get('exclude', {}).get(source, [])
    return [a for item in items for a in ('--exclude', item)]


def with_files(source):
    """The items the manifest `with` map extracts together with `source`."""
    if not MANIFEST.exists():
        return []
    return json.loads(MANIFEST.read_text()).get('with', {}).get(source, [])


def check_one(source, out, leandir):
    """Rebuild one listed module next to the committed one: None when it
    matches, else why not."""
    comps, name, lean = names(source)
    info, why = build(source, out=out, leandir=leandir, holes_pinned=True)
    if not info:
        return 'no longer extracts: %s' % why
    for f in ('Types.lean', 'TypesExternal.lean', 'Funs.lean'):
        a, b = LEANDIR / lean / f, leandir / lean / f
        if a.exists() != b.exists() or (a.exists() and a.read_text() != b.read_text()):
            return 'drift in %s/%s' % (lean, f)
    return None


def check(jobs=1):
    """Rebuild every module in the manifest next to the committed one and fail
    on any difference in its translated Types.lean, TypesExternal.lean or
    Funs.lean: a kernel edit that changes extracted code must be looked at
    before the proofs are trusted again. Modules are independent crates, so
    they are rebuilt `jobs` at a time, each in a process of its own."""
    import tempfile
    from concurrent.futures import ProcessPoolExecutor
    sources = json.loads(MANIFEST.read_text())['modules']
    # same depth as module/<name>, so the relative source paths Aeneas embeds match
    out = ROOT / 'verification/extraction/modulecheck'
    leandir = Path(tempfile.mkdtemp(prefix='nonos-modcheck-'))
    failures = []
    try:
        with ProcessPoolExecutor(max_workers=max(1, jobs)) as ex:
            results = ex.map(check_one, sources, [out] * len(sources), [leandir] * len(sources))
            for source, why in zip(sources, results):
                if why:
                    failures.append((source, why))
    finally:
        shutil.rmtree(out, ignore_errors=True)
        shutil.rmtree(leandir, ignore_errors=True)
    for src, why in failures:
        print('FAIL  %-60s %s' % (src, why))
    print('%d modules, %d failures' % (len(sources), len(failures)))
    return 1 if failures else 0


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n', 1)[0])
    ap.add_argument('files', nargs='*')
    ap.add_argument('--max-files', type=int, default=200)
    ap.add_argument('--jobs', type=int, default=os.cpu_count() or 1,
                    help='modules rebuilt at once by --check')
    ap.add_argument('--check', action='store_true',
                    help='rebuild every module in modules.json and fail on drift')
    a = ap.parse_args()
    if a.check:
        return check(a.jobs)
    rc = 0
    for f in a.files:
        info, why = build(f, a.max_files)
        if info:
            print('ok   %-60s %3d definitions' % (f, info['target_defs']))
            print(json.dumps(info))
        else:
            print('skip %-60s %s' % (f, why))
            rc = 1
    if a.files:
        family_readme.write('module')
    return rc


if __name__ == '__main__':
    sys.exit(main())


def refresh_externals(lean):
    """Drop from a generated module FunsExternal.lean every axiom the shared
    library has since come to define. Returns the axioms still left."""
    for f in ('Types.lean', 'TypesExternal.lean'):
        tp = LEANDIR / lean / f
        if tp.exists():
            t, dropped = strip_shared(tp.read_text())
            if dropped:
                tp.write_text(t)
    path = LEANDIR / lean / 'FunsExternal.lean'
    if not path.exists():
        return []
    have = shared_names()
    text = path.read_text()
    head, sep, rest = text.partition('\n/--')
    blocks = re.split(r'\n(?=/--)', '/--' + rest) if sep else []
    keep = [b for b in blocks
            if not (re.search(r'^axiom\s+([\w.]+)', b, re.M)
                    and re.search(r'^axiom\s+([\w.]+)', b, re.M).group(1) in have)]
    path.write_text(head + ('\n' + '\n'.join(keep) if keep else '\n'))
    return [re.search(r'^axiom\s+([\w.]+)', b, re.M).group(1) for b in keep
            if re.search(r'^axiom\s+([\w.]+)', b, re.M)]
