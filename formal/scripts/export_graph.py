#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
"""Export a Lean tree as a theorem and dependency graph in JSON.

For every declaration of the named modules: its name, kind (theorem, def,
inductive, axiom, opaque), pretty-printed statement, file and line, the
declarations of the tree it uses (looking through auxiliary ones Lean
generates), its axiom closure as `#print axioms` gives it, and a status:

* `sorry`: the closure holds `sorryAx`;
* `trusted hole`: the declaration is an axiom of the tree, or its closure holds
  one (an opaque body the extraction could not translate);
* `proved`: neither.

The exporter is Lean run inside the tree, against its own toolchain and build,
so the graph is what the kernel checked. The output holds no commit or
time, so a tree that has not changed exports the same file. Run it after a
build:

    formal/scripts/export_graph.py --tree formal --out formal/graph.json

Trees: `formal` (kernel-full, Lean 4.15, `lake env lean` in formal/, the
whole-system model and the corpus it cites), `extraction` (kernel-full,
verification/extraction/lean, the code Aeneas translates and its proofs), and
`--custom` for another repository, as shielded-pool runs it.
"""

import argparse
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

EXPORTER = r'''
open Lean Meta Elab Command

private def skipName (env : Environment) (n : Name) : Bool :=
  n.isInternal || isAuxRecursor env n || isNoConfusion env n ||
    (match n with
     | .str _ s => s ∈ ["rec", "recOn", "casesOn", "below", "brecOn", "binductionOn", "ibelow",
         "noConfusionType", "noConfusion", "sizeOf_spec", "inj", "injEq", "ext_iff",
         "eq_def", "eq_1", "eq_2", "eq_3", "eq_4", "eq_5", "eq_6", "eq_7", "eq_8"] ||
         s.startsWith "match_" || s.startsWith "proof_" || s.startsWith "_"
     | _ => false)

#eval show CommandElabM Unit from do
  let env ← getEnv
  let prefixes := ((← IO.getEnv "EXPORT_PREFIXES").getD "").splitOn ","
  let out := (← IO.getEnv "EXPORT_OUT").getD "graph.json"
  let inScope (n : Name) : Option Name := do
    let idx ← env.getModuleIdxFor? n
    let m := env.header.moduleNames[idx.toNat]!
    if prefixes.any (fun p => p != "" && (m.toString == p || m.toString.startsWith (p ++ "."))) then
      some m else none
  let mut axs : Std.HashMap Name (Array Name) := {}
  let rec closure (fuel : Nat) (n : Name) (cache : Std.HashMap Name (Array Name)) :
      Array Name × Std.HashMap Name (Array Name) :=
    match fuel with
    | 0 => (#[], cache)
    | fuel + 1 =>
      match cache.get? n with
      | some a => (a, cache)
      | none =>
        match env.find? n with
        | none => (#[], cache)
        | some ci =>
          if ci matches .axiomInfo _ then (#[n], cache.insert n #[n]) else
          Id.run do
            let mut acc : Array Name := #[]
            let mut c := cache.insert n #[]
            for u in ci.getUsedConstantsAsSet.toList do
              let (a, c') := closure fuel u c
              c := c'
              for x in a do
                unless acc.contains x do acc := acc.push x
            (acc, c.insert n acc)
  let mut rows : Array Json := #[]
  for (n, ci) in env.constants.map₁.toList do
    let some m := inScope n | continue
    if skipName env n then continue
    let kind := match ci with
      | .thmInfo _ => "theorem" | .defnInfo _ => "def" | .axiomInfo _ => "axiom"
      | .opaqueInfo _ => "opaque" | .inductInfo _ => "inductive" | _ => ""
    if kind == "" then continue
    let mut uses : Array Name := #[]
    let mut seen : NameSet := {}
    let mut work := ci.getUsedConstantsAsSet.toList
    while !work.isEmpty do
      let u := work.head!
      work := work.tail!
      if seen.contains u then continue
      seen := seen.insert u
      if (inScope u).isNone then continue
      if skipName env u then
        if let some uci := env.find? u then work := work ++ uci.getUsedConstantsAsSet.toList
      else if u != n then uses := uses.push u
    let (a, axs') := closure 100000 n axs
    axs := axs'
    let stmt ← liftTermElabM do
      try pure ((← ppExpr ci.type).pretty 100) catch _ => pure s!"{ci.type}"
    let line ← liftCoreM do
      match ← findDeclarationRanges? n with
      | some r => pure r.selectionRange.pos.line
      | none => pure 0
    rows := rows.push <| Json.mkObj [
      ("name", toJson n.toString), ("kind", toJson kind), ("module", toJson m.toString),
      ("line", toJson line), ("statement", toJson stmt),
      ("uses", toJson (uses.map (·.toString))), ("axioms", toJson (a.map (·.toString)))]
  IO.FS.writeFile out (Json.compress (Json.arr rows))
'''

CORE_AXIOMS = {'propext', 'Classical.choice', 'Quot.sound'}

# Each kernel-full tree: the directory it builds in, the modules it exports,
# the roots to import, and where the source of a module sits.
TREES = {
    'formal': {
        'cwd': 'formal', 'run': ['lake', 'env', 'lean'],
        'prefixes': ['Formal', 'Nonos'], 'imports': ['Formal', 'Nonos'],
        "src": {'Formal': 'formal', 'Nonos': 'verification/lean'},
    },
    'extraction': {
        'cwd': 'verification/extraction/lean', 'run': ['lean'], 'lake_path': True,
        'discover': True, "src_dir": 'verification/extraction/lean',
    },
}


def discover(cwd, src_dir):
    """Every library of the lakefile and every module of it that is built."""
    import re
    names = re.findall(r'\[\[lean_lib\]\]\s*name\s*=\s*"([^"]+)"', (cwd / 'lakefile.toml').read_text())
    built = cwd / '.lake' / 'build' / 'lib' / 'lean'
    mods = []
    for n in names:
        files = ([cwd / f'{n}.lean'] if (cwd / f'{n}.lean').exists() else []) + \
            sorted((cwd / n).rglob('*.lean') if (cwd / n).is_dir() else [])
        for f in files:
            rel = f.relative_to(cwd).with_suffix('')
            if (built / rel).with_suffix('.olean').exists():
                mods.append('.'.join(rel.parts))
    return names, mods, {n: src_dir for n in names}


def status(row, tree_axioms):
    if "sorryAx" in row['axioms']:
        return "sorry"
    if row['kind'] == 'axiom' or any(a in tree_axioms for a in row['axioms']):
        return 'trusted hole'
    return 'proved'


def run_lean(cwd, run, prefixes, imports, env):
    with tempfile.TemporaryDirectory() as tmp:
        lean_file = Path(tmp) / 'Export.lean'
        out = Path(tmp) / 'graph.json'
        lean_file.write_text(''.join(f'import {m}\n' for m in imports) + 'import Lean\n' + EXPORTER)
        e = dict(os.environ, **(env or {}))
        e['EXPORT_PREFIXES'] = ','.join(prefixes)
        e['EXPORT_OUT'] = str(out)
        r = subprocess.run(run + [str(lean_file)], cwd=cwd, env=e, capture_output=True, text=True)
        print(f'export_graph: {len(imports)} modules, exit {r.returncode}', file=sys.stderr)
        if r.returncode != 0 or not out.exists():
            sys.exit(f'export_graph: Lean failed in {cwd}:\n{r.stdout}{r.stderr}')
        return json.loads(out.read_text())


READER = r"""
import Lean
open Lean in
#eval show IO Unit from do
  let mods := (← IO.FS.readFile ((← IO.getEnv "EXPORT_MODULES").getD "")).splitOn "\n"
    |>.filter (· ≠ "")
  let mut out : Array Json := #[]
  for m in mods do
    let (md, _) ← readModuleData (← findOLean m.toName)
    out := out.push (Json.mkObj [("module", toJson m),
      ("imports", toJson (md.imports.map (·.module.toString))),
      ("names", toJson (md.constNames.map (·.toString)))])
  IO.FS.writeFile ((← IO.getEnv "EXPORT_OUT").getD "") (Json.compress (Json.arr out))
"""


def plan(cwd, run, imports, env):
    """Batches of modules that share an environment. Separately extracted
    crates can declare the same name, and two such modules cannot be imported
    together. The declared names and imports of every module are read from
    its .olean, without building an environment, and the modules are packed
    first fit into batches whose import closures declare no name twice."""
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "mods.txt").write_text("\n".join(imports))
        (Path(tmp) / "Read.lean").write_text(READER)
        e = dict(os.environ, **(env or {}))
        e["EXPORT_MODULES"] = str(Path(tmp) / "mods.txt")
        e["EXPORT_OUT"] = str(Path(tmp) / "mods.json")
        r = subprocess.run(run + [str(Path(tmp) / "Read.lean")], cwd=cwd, env=e,
                           capture_output=True, text=True)
        if r.returncode != 0:
            sys.exit(f"export_graph: reading modules failed:\n{r.stdout}{r.stderr}")
        info = {m["module"]: m for m in json.loads((Path(tmp) / "mods.json").read_text())}
    closure = {}

    def clo(m):
        if m not in closure:
            closure[m] = {m}
            for i in info[m]["imports"]:
                if i in info:
                    closure[m] |= clo(i)
        return closure[m]
    owners = {}
    for m, r in info.items():
        for n in r["names"]:
            owners.setdefault(n, set()).add(m)
    rivals = {}
    for ms in owners.values():
        if len(ms) > 1:
            for m in ms:
                rivals.setdefault(m, set()).update(ms - {m})
    batches = []
    for m in imports:
        c = clo(m)
        ban = set().union(*(rivals.get(x, set()) for x in c))
        for b in batches:
            if not (c & b["ban"]) and not (ban & b["clo"]):
                b["mods"].append(m)
                b["clo"] |= c
                b["ban"] |= ban
                break
        else:
            batches.append({"mods": [m], "clo": set(c), "ban": ban})
    return [b["mods"] for b in batches]


def run_batched(cwd, run, prefixes, imports, env):
    """Every module once, in batches that share an environment."""
    rows = []
    for mods in plan(cwd, run, imports, env):
        rows += run_lean(cwd, run, prefixes, mods, env)
    return rows


def export(cwd, run, prefixes, imports, src, env=None):
    raw = run_batched(cwd, run, prefixes, imports, env)
    seen = set()
    rows = []
    for r in raw:
        key = (r['name'], r['module'])
        if key not in seen:
            seen.add(key)
            rows.append(r)
    # Declarations Lean generates (constructor indices and the like) carry no
    # source position; they are not part of the graph.
    rows = [r for r in rows if r['line'] > 0]
    names = {r['name'] for r in rows}
    tree_axioms = {r['name'] for r in rows if r['kind'] == 'axiom'} | \
        {a for r in rows for a in r['axioms'] if a not in CORE_AXIOMS and a != "sorryAx"}
    for r in rows:
        top = r['module'].split('.')[0]
        base = src.get(top, '')
        r['file'] = str(Path(base) / (r['module'].replace('.', '/') + '.lean'))
        r['uses'] = sorted(u for u in r['uses'] if u in names)
        r['axioms'] = sorted(r['axioms'])
        r["status"] = status(r, tree_axioms)
        del r['module']
    rows.sort(key=lambda r: (r['name'], r['file']))
    return rows


def write(rows, tree, out):
    counts = {}
    for r in rows:
        counts[r["status"]] = counts.get(r["status"], 0) + 1
    doc = {'tree': tree, 'declarations': len(rows), "status": counts}
    with open(out, 'w') as f:
        head = json.dumps(doc, sort_keys=True)[:-1]
        f.write(head + ', "graph": [\n')
        f.write(',\n'.join(json.dumps(r, sort_keys=True, ensure_ascii=False) for r in rows))
        f.write('\n]}\n')
    print(f'export_graph: {len(rows)} declarations, {counts}, to {out}')


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n', 1)[0])
    ap.add_argument('--tree', choices=sorted(TREES), help='a kernel-full tree')
    ap.add_argument('--custom', action="store_true",
                    help='another tree: give --cwd, --run, --prefixes, --imports')
    ap.add_argument('--cwd')
    ap.add_argument('--run', help='the Lean command, space-separated')
    ap.add_argument('--prefixes', help='comma-separated module prefixes')
    ap.add_argument('--imports', help='comma-separated root modules')
    ap.add_argument('--src', default='', help='the source directory of the modules')
    ap.add_argument('--lean-path', help='LEAN_PATH for a tree built without lake')
    ap.add_argument('--out', required=True)
    a = ap.parse_args()
    repo = Path(subprocess.run(['git', 'rev-parse', '--show-toplevel'], capture_output=True,
                               text=True).stdout.strip())
    if a.tree:
        t = TREES[a.tree]
        if t.get('discover'):
            prefixes, imports, src = discover(repo / t['cwd'], t["src_dir"])
        else:
            prefixes, imports, src = t['prefixes'], t['imports'], t["src"]
        env = None
        if t.get('lake_path'):
            lp = subprocess.run(['lake', 'env', 'printenv', 'LEAN_PATH'], cwd=repo / t['cwd'],
                                capture_output=True, text=True, check=True).stdout.strip()
            env = {'LEAN_PATH': lp}
        rows = export(repo / t['cwd'], t['run'], prefixes, imports, src, env)
        name = a.tree
    elif a.custom:
        prefixes = a.prefixes.split(',')
        src = {p.split('.')[0]: a.src for p in prefixes}
        env = {'LEAN_PATH': a.lean_path} if a.lean_path else None
        rows = export(Path(a.cwd).resolve(), a.run.split(), prefixes, a.imports.split(','),
                              src, env)
        name = prefixes[0]
    else:
        ap.error('give --tree or --custom')
    write(rows, name, a.out)


if __name__ == '__main__':
    main()
