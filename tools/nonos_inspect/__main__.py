# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""nonos-inspect: what a built program is and which kernel calls it makes.

usage: nonos-inspect ELF [--manifest CAPSULE_MK] [--root DIR] [--json]

ELF is a built capsule. CAPSULE_MK is its Capsule.mk; without it, the one
under userland/ whose CAPSULE_BIN_NAME is the file's name. --json prints
the same facts as one JSON object.

exit status: 0 every call is granted; 1 a call needs a right the manifest
neither grants nor lists as optional; 2 the file, the manifest or the
disassembler could not be read; 64 a wrong option"""

import json
import os
import re
import sys
from pathlib import Path

from . import calls as calls_, disasm, elf as elf_, rights

ROOT = Path(__file__).resolve().parents[2]


def capsule_mk(root, name):
    """The Capsule.mk under userland/ that builds `name`, or None."""
    for mk in sorted(Path(root).glob("userland/*/Capsule.mk")):
        if re.search(rf"^CAPSULE_BIN_NAME\s*:?=\s*{re.escape(name)}\s*$", mk.read_text(encoding="utf-8"), re.M):
            return mk
    return None


def inspect(path, root=ROOT, mk=None, env=None):
    """{facts} of a file: what it is, its calls and its rights."""
    e = elf_.read(Path(path).read_bytes())
    insns = disasm.run(path, root, env)
    found = calls_.find(insns)
    abi_ = rights.abi(root)
    mk = mk or capsule_mk(root, Path(path).name)
    man = rights.manifest(mk) if mk else None
    v = rights.verdict(abi_, man, found, rights.ipc_rights(root)) if man else None
    count = {}
    for s in found.sites:
        name = abi_.names.get(s.tag, "?") if s.tag is not None else "?"
        count[name] = count.get(name, 0) + 1
    return {
        "file": str(path), "machine": e.machine, "type": {2: "exec", 3: "dyn"}.get(e.kind, str(e.kind)), "size": e.size,
        "sha256": e.sha256, "entry": e.entry,
        "segments": [{"kind": p.kind, "vaddr": p.vaddr, "filesz": p.filesz, "memsz": p.memsz, "mode": p.mode} for p in e.segments],
        "sections": [{"name": s.name, "addr": s.addr, "size": s.size, "mode": s.mode} for s in e.sections if s.name],
        "wx": [p.vaddr for p in e.wx], "relro": e.relro, "insns": len(insns),
        "syscalls": found.syscalls, "gates": found.gates,
        "sites": [{"addr": s.addr, "tag": s.tag, "name": abi_.names.get(s.tag) if s.tag is not None else None,
                   "load": s.load, "why": s.why, "gate": s.gate} for s in found.sites],
        "count": count, "complete": not found.unknown,
        "manifest": str(mk) if mk else None,
        "rights": None if v is None else {
            "granted": rights.names_of(abi_, man.required), "optional": rights.names_of(abi_, man.optional),
            "used": [{"call": n, "needs": w} for n, w in v.used], "granted_used": v.granted_used,
            "refused": [{"call": n, "needs": w, "optional": o} for n, w, o in v.refused],
            "unneeded": v.unneeded, "unseen": v.unseen, "unknown_tags": v.unknown_tags, "fails": v.fails,
            "by_ipc": [{"right": r, "service": s} for r, s in v.by_ipc]},
    }


def text(f):
    """The facts as lines of text."""
    hexa = lambda v: f"0x{v:x}"
    out = [f"{Path(f['file']).name}  {f['machine']}  {f['type']}  {f['size']} bytes  sha256 {f['sha256']}",
           f"entry {hexa(f['entry'])}  insns {f['insns']}  syscall instructions {len(f['syscalls'])}  "
           f"gates {' '.join(map(hexa, f['gates'])) or '-'}  sites {len(f['sites'])}",
           f"w^x {'held' if not f['wx'] else 'broken at ' + ' '.join(map(hexa, f['wx']))}  relro {f['relro']}", "", "segments"]
    out += [f"  {p['mode']}  {hexa(p['vaddr']):>12}  file {p['filesz']:>8}  mem {p['memsz']:>8}  type {hexa(p['kind'])}" for p in f["segments"]]
    out += ["", "sections"] + [f"  {s['mode']}  {hexa(s['addr']):>12}  {s['size']:>8}  {s['name']}" for s in f["sections"]]
    out += ["", "sites"]
    for s in f["sites"]:
        where = f"  {hexa(s['addr']):>10}  "
        if s["tag"] is None:
            out.append(where + f"?  {s['why']}")
        else:
            out.append(where + f"{s['name'] or '?'}  {hexa(s['tag'])}" + (f"  via {hexa(s['gate'])}" if s["gate"] is not None else ""))
    out.append("  " + "  ".join(f"{k} {v}" for k, v in sorted(f["count"].items(), key=lambda kv: (-kv[1], kv[0]))))
    if not f["complete"]:
        out.append(f"  {sum(1 for s in f['sites'] if s['tag'] is None)} unknown: the list is not complete")
    r = f["rights"]
    out += ["", "rights" + (f"  {f['manifest']}" if f["manifest"] else "")]
    if r is None:
        out.append("  no Capsule.mk")
        return out
    out.append("  granted      " + (" ".join(r["granted"]) or "-"))
    out.append("  optional     " + (" ".join(r["optional"]) or "-"))
    for u in r["used"]:
        out.append(f"  {u['call']}  needs {' '.join(u['needs']) or '-'}")
    out.append("  used         " + (" ".join(r["granted_used"]) or "-"))
    for x in r["refused"]:
        out.append(f"  refused      {x['call']} needs {x['needs']}" + ("  optional" if x["optional"] else ""))
    out.append("  unneeded     " + ("? (unknown sites)" if r["unneeded"] is None else " ".join(r["unneeded"]) or "-"))
    out.append("  not at a syscall  " + (" ".join(r["unseen"]) or "-"))
    out.append("  asked by a peer   " + (" ".join(f"{b['right']} ({b['service']})" for b in r["by_ipc"]) or "-"))
    if r["unknown_tags"]:
        out.append("  tags no table names  " + " ".join(map(hexa, r["unknown_tags"])))
    return out


def main(argv=None, env=None):
    argv = sys.argv[1:] if argv is None else argv
    if argv in (["-h"], ["--help"]):
        print(__doc__)
        return 0
    args, opts, i = [], {}, 0
    while i < len(argv):
        if argv[i] == "--json":
            opts["json"] = True
        elif argv[i] in ("--manifest", "--root") and i + 1 < len(argv):
            opts[argv[i][2:]] = argv[i + 1]
            i += 1
        elif argv[i].startswith("-"):
            print(f"nonos-inspect: no option {argv[i]}", file=sys.stderr)
            return 64
        else:
            args.append(argv[i])
        i += 1
    if len(args) != 1:
        print("usage: nonos-inspect ELF [--manifest CAPSULE_MK] [--root DIR] [--json]", file=sys.stderr)
        return 64
    try:
        f = inspect(args[0], Path(opts.get("root", ROOT)), opts.get("manifest"), env if env is not None else os.environ)
    except (OSError, elf_.ElfError, disasm.Missing, RuntimeError) as e:
        print(f"nonos-inspect: {args[0]}: {e}", file=sys.stderr)
        return 2
    print(json.dumps(f, indent=1) if opts.get("json") else "\n".join(text(f)))
    return 1 if f["rights"] and f["rights"]["fails"] else 0


if __name__ == "__main__":
    sys.exit(main())
