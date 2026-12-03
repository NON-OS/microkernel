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
"""Prove, function by function, that extracted kernel code never fails.

The kernel builds with overflow-checks on and panic = "abort", so an
arithmetic overflow, an out-of-bounds index, a division by zero, an unwrap of
None or an explicit panic halts the machine. Aeneas makes every one of those
an explicit `fail` in the extracted Lean. For each function a generated module
translated from its kernel file, this states

    theorem <f>_never_fails <args> : <f> <args> ⦃ _ => True ⦄

(f returns `ok` on every input) and tries one fixed proof. Lean decides: the
module is compiled, every theorem Lean rejects is removed, and the module is
compiled again until it is clean. A theorem whose axiom closure is not within
propext, Classical.choice and Quot.sound is removed too, so a function that
calls an opaque declaration Aeneas could not translate is not counted.

What survives is a theorem about the code that runs; what is removed is
written to a report as a function that may fail on some input, which is either
a precondition its callers must keep or a way to halt the kernel.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LEAN = ROOT / 'verification/extraction/lean'
NE = LEAN / 'NonosExtraction'
STD_AXIOMS = {'propext', 'Classical.choice', 'Quot.sound'}

DOC_DEF = re.compile(
    r"/-- \[([^\]]+)\]:[^\n]*\n\s*Source: '([^']+)'[^\n]*?(?:\n[^\n]*?)*?-/\s*\n"
    r"((?:@\[[^\]]*\]\s*\n)?)((?:noncomputable |partial |private )*)def\s+([^\s(:{\[]+)"
    r"(.*?):=", re.S)
# Written out in every theorem rather than behind a macro: Lean reports an
# error raised inside a macro at the macro's definition, which would hide which
# theorem failed.
TACTIC = """  first
  | no_sorry (unfold {name}; (try simp only [global_simps, lift]); step* <;> first | scalar_tac | (simp_all [Nat.mod_le]) | omega)
  | no_sorry (simp [{name}, lift])
  | no_sorry (unfold {name}; (try simp only [global_simps]); step* <;> first | scalar_tac | (simp_all [Nat.mod_le]) | omega)
  | no_sorry (unfold {name}; simp_all)
  | no_sorry (unfold {name}; (try simp only [global_simps, lift]); split <;> (step* <;> first | scalar_tac | (simp_all [Nat.mod_le]) | omega))
  | no_sorry (unfold {name}; simp_all [core.ops.range.RangeInclusive.contains, core.cmp.PartialOrd.le_body,
      core.cmp.PartialOrd.lt_body] <;> (try step*) <;> first | scalar_tac | simp_all | omega)
  | no_sorry (unfold {name}; (try simp only [global_simps, lift]); repeat' (first | step | split); all_goals (first | scalar_tac | simp_all | omega))
"""
# A library combinator's specification asks that its closure never fail; the
# closure is a function of this module, so unfold it in place and prove it.
CLOSURE_ALT = """  | no_sorry (unfold {name}; (try simp only [global_simps, lift]); step* <;> (intros; (try simp only [{closures}]); (try dsimp only); step* <;> first | scalar_tac | simp_all | omega))
"""
# A loop never fails if a measure on its state decreases at every step it
# continues; loop.spec_decr_nat with a trivial invariant. Each measure is
# tried in turn: counting up within the width, counting down, or walking an
# index towards a slice's length.
LOOP_TAC = """  | no_sorry (unfold {name}; apply loop.spec_decr_nat (fun (j : {ty}) => {measure}) (fun _ => True); (case hInv => trivial); (case hBody => intro j _; unfold {name}.body; (try simp only [global_simps, lift, core.option.OptionShared0T.copied, core.option.Option.Insts.CoreCmpPartialEqOption.eq, bind_tc_ok]); step* <;> (try split) <;> (try simp_all) <;> (try step*) <;> first | scalar_tac | simp_all | omega))
"""
# A loop over a range never fails while the range's end stays within the
# bound its callers pass: the measure is the count of indices left, and the
# invariant is the bound. The theorem carries the bound as a hypothesis, which
# a caller passing a literal range discharges.
RANGE_LOOP_TAC = """  no_sorry (unfold {name}; apply loop.spec_decr_nat (fun (x : {state}) => x.1.end.val - x.1.start.val) (fun x => x.1.end.val ≤ {bound}); (case hInv => exact hbound); (case hBody => intro x hinv; obtain ⟨it, st⟩ := x; unfold {name}.body; simp only at hinv ⊢; by_cases hlt : it.start.val < it.end.val <;> step* <;> (try simp_all) <;> (try step*) <;> scalar_tac))
"""
MACRO = ""


def binders(sig):
    """Split a def's binder text into a list of binder groups."""
    out, depth, cur = [], 0, ''
    for ch in sig:
        if ch in '([{⦃' and depth == 0:
            cur = ch
            depth = 1
            continue
        if depth:
            if ch in '([{⦃':
                depth += 1
            elif ch in ')]}⦄':
                depth -= 1
                if depth == 0:
                    out.append(cur + ch)
                    cur = ''
                    continue
            cur += ch
    return out


def candidates(text, source):
    ns = re.search(r'^namespace (\S+)', text, re.M)
    ns = ns.group(1) if ns else None
    out = []
    for dm in DOC_DEF.finditer(text):
        rust, src, attr, mods, name, rest = dm.groups()
        after = text[dm.end():dm.end() + 600]
        # every kernel function the module translated, dependencies included,
        # so that callees get specifications their callers can step over
        if source == '*':
            if src.startswith('/rustc') or 'library/' in src or '/src/' not in '/' + src:
                continue
        elif not src.endswith(source):
            continue
        loop = None
        if 'partial' in mods:
            continue
        if 'loop' in name:
            # a loop whose state is one unsigned counter: try to prove it
            # terminates with a measure, see LOOP_TAC; loop bodies and loops
            # over tuples of state are left out
            if 'rust_loop]' not in attr:
                continue
            lm = re.match(r'\s*(?:do\s*)?loop\s*\(fun (\w+) =>\s*([\w.]+)[^)]*\)\s*(\w+)\s*\n', after)
            tm = re.match(r'\s*(?:do\s*)?loop\s*\(fun \(([^)]*)\) =>\s*([\w.]+)[\s\S]*?\)\s*\(([^)]*)\)\s*\n', after)
            if lm and lm.group(2) == name + '.body':
                loop = lm.group(3)
            elif tm and tm.group(2) == name + '.body':
                # a loop over a range, its state a tuple headed by the range:
                # safe for the bounds its callers pass, see RANGE_LOOP_TAC
                loop = tuple(x.strip() for x in tm.group(3).split(','))
            else:
                continue
        m = re.match(r'(.*?)(?:^|\s):\s*(Result\b.*)$', rest.strip(), re.S)
        if not m:
            continue  # a constant or a type, not a function
        groups = binders(m.group(1))
        args = []
        for g in groups:
            if g[0] != '(':
                continue
            inner = g[1:-1]
            if ':' not in inner:
                break
            names = inner.split(':', 1)[0].split()
            args.extend(names)
        else:
            c = {'rust': rust, 'lean': name, 'binders': ' '.join(groups), 'args': args}
            if loop:
                tys = {}
                for g in groups:
                    if g[0] == '(' and ':' in g:
                        ns_, ty = g[1:-1].split(':', 1)
                        for n in ns_.split():
                            tys[n] = ty.strip()
                if isinstance(loop, tuple):
                    if tys.get(loop[0]) != 'core.ops.range.Range Std.Usize' or \
                            any(n not in tys for n in loop):
                        continue
                    # the bound is the end of the literal range each caller
                    # passes; one theorem per distinct bound
                    ends = sorted({int(e) for e in re.findall(
                        re.escape(name) + r'\s*\{\s*start := [^,]*,\s*«end» := (\d+)#usize\s*\}', text)})
                    if not ends:
                        continue
                    c['range_loop'] = {'iter': loop[0], 'state': ' × '.join(tys[n] for n in loop),
                                       'bound': ends[-1]}
                    out.append(c)
                    continue
                ty = tys.get(loop, '')
                if ty not in ('Std.Usize', 'Std.U8', 'Std.U16', 'Std.U32', 'Std.U64'):
                    continue
                measures = ['(2 ^ 128 - j.val)', 'j.val']
                measures += ['(%s.length - j.val)' % n for n, t in tys.items()
                             if t.startswith(('Slice ', 'alloc.vec.Vec '))]
                c['loop'] = {'ty': ty, 'measures': measures}
            out.append(c)
    return ns, out


def safe(name):
    return re.sub(r'[^A-Za-z0-9_]', '_', name)


def emit(module, ns, cands, keep, closures=()):
    lines = ['-- Generated by tools/extraction/never_fails.py. Do not edit by hand.',
             '-- Each theorem: the extracted kernel function returns `ok` on every input.',
             'import %s' % (lib_import(module) if is_lib(module) else
                            'NonosExtraction.' + (module + '.Funs' if (NE / module).is_dir() else module)),
             'import NonosExtraction.Std.Tactic',
             'open Aeneas Aeneas.Std Result',
             'set_option linter.unusedTactic false',
             'set_option linter.unreachableTactic false',
             'set_option linter.unnecessarySeqFocus false',
             'set_option maxHeartbeats 400000']
    if ns:
        lines.append('open %s' % ns)
    lines.append('namespace NonosExtraction.%sRefinement' % ns_name(module))
    starts = {}
    for c in cands:
        if c['lean'] not in keep:
            continue
        thm = '%s_never_fails' % safe(c['lean'])
        call = ' '.join([c['lean']] + c['args'])
        lines.append('')
        starts[len(lines) + 1] = c['lean']
        lines.extend(('/-- `%s` never fails. Tagged so that the functions calling it can\n'
                      '    step over the call. -/' % c['rust'].split('::')[-1]).split('\n'))
        lines.append('@[step]')
        binders = c['binders']
        if c.get('range_loop'):
            binders += ' (hbound : %s.end.val ≤ %d)' % (c['range_loop']['iter'], c['range_loop']['bound'])
        lines.append('theorem %s %s :' % (thm, binders))
        lines.append('    %s ⦃ _ => True ⦄ := by' % call)
        tac = TACTIC
        if c.get('range_loop'):
            tac = RANGE_LOOP_TAC.replace('{state}', c['range_loop']['state']).replace(
                '{bound}', str(c['range_loop']['bound']))
        elif c.get('loop'):
            tac = '  first\n' + ''.join(LOOP_TAC.replace('{ty}', c['loop']['ty']).replace('{measure}', m)
                                       for m in c['loop']['measures'])
        elif closures:
            tac += CLOSURE_ALT.replace('{closures}', ', '.join(closures))
        lines.extend(tac.format(name=c['lean']).rstrip('\n').split('\n'))
    lines.append('')
    for c in cands:
        if c['lean'] in keep:
            lines.append('#print axioms NonosExtraction.%sRefinement.%s_never_fails'
                         % (ns_name(module), safe(c['lean'])))
    lines.append('end NonosExtraction.%sRefinement' % ns_name(module))
    return '\n'.join(lines) + '\n', starts


def compile_file(path, env):
    p = subprocess.run(['lake', 'env', 'lean', str(path)], cwd=LEAN, capture_output=True,
                       text=True, env=env, timeout=3600)
    return p.returncode, p.stdout + p.stderr


def owner(line, starts):
    best = None
    for ln, name in starts.items():
        if ln <= line and (best is None or ln > best[0]):
            best = (ln, name)
    return best[1] if best else None


def is_lib(module):
    """A library of its own beside NonosExtraction (CapTable, Allowlist,
    Policy), named `lib:<Name>`: its Funs.lean is at the package root."""
    return module.startswith('lib:')


def lib_import(module):
    return '%s.Funs' % module[4:]


def ns_name(module):
    return '%sLib' % module[4:] if is_lib(module) else module


def run(module, source, env, out_name=None):
    if is_lib(module):
        text = (LEAN / module[4:] / 'Funs.lean').read_text()
        out = NE / ('%sLibRefinement.lean' % module[4:])
        return prove(module, source, env, text, out)
    split = (NE / module).is_dir()
    text = (NE / module / 'Funs.lean' if split else NE / ('%s.lean' % module)).read_text()
    out = NE / module / 'Refinement.lean' if split else NE / ('%sRefinement.lean' % module)
    if out_name:
        out = NE / module / out_name
    return prove(module, source, env, text, out)


def prove(module, source, env, text, out):
    ns, cands = candidates(text, source)
    closures = sorted(set(re.findall(r'^def\s*\n?\s*(\S+\.closure\.Insts\.\S+\.call_(?:once|mut))\b', text, re.M)))
    keep = {c['lean'] for c in cands}
    failed = {}
    for _ in range(12):
        if not keep:
            break
        body, starts = emit(module, ns, cands, keep, closures)
        out.write_text(body)
        rc, log = compile_file(out, env)
        bad = set()
        for m in re.finditer(r':(\d+):\d+: error', log):
            o = owner(int(m.group(1)), starts)
            if o:
                bad.add(o)
        if rc != 0 and not bad:
            failed.update({k: 'module failed to compile' for k in keep})
            keep = set()
            break
        if bad:
            # A theorem that failed is still added with a sorry, and its callers
            # inherit it; judge axioms only once a round compiles with no error.
            for b in bad:
                failed.setdefault(b, 'not proved')
            keep -= bad
            continue
        for m in re.finditer(r"'NonosExtraction\.\w+Refinement\.(\w+)_never_fails' depends on axioms: \[([^\]]*)\]", log):
            axs = {a.strip() for a in m.group(2).split(',') if a.strip()}
            if axs - STD_AXIOMS:
                for c in cands:
                    if safe(c['lean']) == m.group(1) and c['lean'] in keep:
                        bad.add(c['lean'])
                        failed[c['lean']] = 'axioms: %s' % sorted(axs - STD_AXIOMS)
        if not bad:
            break
        keep -= bad
    if not keep:
        if out.exists():
            out.unlink()
    proved = sorted(keep)
    return {'module': module, 'source': source, 'candidates': len(cands),
            'proved': proved, 'may_fail': failed}


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n', 1)[0])
    ap.add_argument('pairs', nargs='+', help='MODULE=kernel/source/path.rs')
    a = ap.parse_args()
    import os
    env = dict(os.environ)
    results = []
    for pr in a.pairs:
        module, source = pr.split('=', 1)
        r = run(module, source, env)
        print('%-48s proved %3d / %3d' % (module, len(r['proved']), r['candidates']), flush=True)
        results.append(r)
    print(json.dumps(results))
    return 0


if __name__ == '__main__':
    sys.exit(main())
