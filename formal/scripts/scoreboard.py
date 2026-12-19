#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# The verification scoreboard, measured from a built kernel image.
#
# The denominator is what the image holds, never what the tree holds, so dead
# source cannot pad it:
#   functions   every function symbol defined in the ELF (llvm-nm), split by
#               the crate that owns it; with --dwarf-obj, also every function DWARF
#               says has code in the image, inlined copies included
#   sources     the files rustc compiled into it (cargo dep-info .d file)
#   unsafe/asm  every unsafe block, unsafe fn, unsafe impl and asm macro in
#               those files
#   assumptions every row of verification/ASSUMPTIONS.md, by kind
#
# The numerators come from the proof trees:
#   extracted   an Aeneas definition whose Source: line names the function
#               file and whose name ends in the function name
#   property    extracted, and named by a theorem in a *Refinement*.lean module
#               other than the generated "wrapper is its method" floor
#   formal      extracted, and named in a module that imports formal/, or by
#               a theorem whose statement also names the formal/ model, in a
#               module that imports formal/ through another
#   spec        refined to a whole-kernel abstract specification: none exists
#               yet, and the count says so rather than borrowing another tier
#   tested      the file of the function is included by #[path] into a *_proofs
#               crate (unit tests, Kani or differential tests), not extracted
#
# Matching is by (module path, function name). A generic instantiated many
# times is one function. A name the matcher cannot place is counted as
# unproved, never as proved. Usage:
#   python3 -I formal/scripts/scoreboard.py --elf <kernel ELF> --deps <.d file>
#       [--dwarf-obj <post-LTO .o of the same commit>] [--out formal/SCOREBOARD.md] [--json formal/scoreboard.json]

import argparse
import glob
import json
import os
import re
import subprocess
import sys
from collections import Counter, defaultdict

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "tools", "extraction"))
import holes  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
KERNEL_CRATE = "nonos_kernel"
STATUS_FILE = os.path.join(ROOT, "formal", "scoreboard-status.json")

# the open assumptions of published kernel verification, and the theorem, if
# any, by which NONOS closes each. A row moves to "closed" only by naming a
# theorem that exists, is bound to running code and has a standard axiom
# closure; scoreboard-status.json carries that name.
KERNEL_OPEN = [
    ("multicore", "every verified configuration runs on one core"),
    ("dma-without-iommu", "the CPU and MMU are assumed the only memory masters"),
    ("boot-code", "the boot code is assumed, not verified"),
    ("hand-written-assembly", "the hand-written assembly is assumed"),
    ("tlb-and-cache", "cache and TLB management are machine-interface axioms"),
    ("timing-channels", "confidentiality excludes timing; time protection unproved"),
    ("compiler-trust-x86", "binary validation covers 32-bit ARM only; x86 trusts the compiler"),
]

NM_FUNC_TYPES = {"T", "t", "W", "w"}


def tool(name):
    sysroot = subprocess.run(
        ["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True,
        cwd=ROOT).stdout.strip()
    host = [l.split(": ")[1] for l in subprocess.run(
        ["rustc", "-vV"], capture_output=True, text=True, check=True,
        cwd=ROOT).stdout.splitlines() if l.startswith("host: ")][0]
    path = os.path.join(sysroot, "lib", "rustlib", host, "bin", name)
    if not os.path.exists(path):
        sys.exit(f"scoreboard: {name} not found; install the llvm-tools component")
    return path


# ---------------------------------------------------------------- the image

def split_symbol(sym):
    """Return (crate, module path, type or None, function) for a demangled
    Rust symbol, or None for a symbol that is not a Rust path."""
    s = re.sub(r"::h[0-9a-f]{16}$", "", sym)
    s = re.sub(r"\.llvm\.\d+$", "", s)
    m = re.match(r"^<(.+?)(?: as (.+?))?>::([A-Za-z_][A-Za-z0-9_]*)", s)
    if m:
        self_ty, fn = m.group(1), m.group(3)
        self_ty = re.sub(r"<.*", "", self_ty).lstrip("&*").replace("mut ", "").replace("const ", "")
        parts = self_ty.split("::")
        if len(parts) < 2:
            # a primitive or foreign self type: own it by the trait crate
            tr = (m.group(2) or "").split("::")
            return (tr[0] if tr and tr[0] else "?", "", parts[-1], fn)
        return (parts[0], "::".join(parts[1:-1]), parts[-1], fn)
    s = re.sub(r"::\{\{closure\}\}.*$", "", s)
    s = re.sub(r"<.*?>", "", s)
    parts = [p for p in s.split("::") if p]
    if len(parts) < 2 or not re.match(r"^[A-Za-z_][A-Za-z0-9_]*$", parts[-1]):
        return None
    crate, rest = parts[0], parts[1:]
    if len(rest) >= 2 and rest[-2][:1].isupper():
        return (crate, "::".join(rest[:-2]), rest[-2], rest[-1])
    return (crate, "::".join(rest[:-1]), None, rest[-1])


def image_functions(elf):
    out = subprocess.run([tool("llvm-nm"), "--demangle", "--defined-only", elf],
                         capture_output=True, text=True, check=True).stdout
    funcs = []
    for line in out.splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[1] in NM_FUNC_TYPES:
            funcs.append(parts[2])
    return funcs


def which(name):
    for d in os.environ.get("PATH", "").split(os.pathsep):
        if os.path.exists(os.path.join(d, name)):
            return os.path.join(d, name)
    sys.exit(f"scoreboard: {name} not found")


def demangle(names):
    out = subprocess.run([which("llvm-cxxfilt")], input="\n".join(names),
                         capture_output=True, text=True, check=True).stdout.splitlines()
    return dict(zip(names, out))


DIE = re.compile(r"^0x[0-9a-f]+:(\s+)DW_TAG_(\w+)")
STR_ATTR = re.compile(r'DW_AT_(linkage_name|abstract_origin|specification|name|decl_file)\s+\((?:0x[0-9a-f]+ )?"([^"]+)"\)')


def dwarf_functions(obj, elf):
    """Every function with code in the linked image, as {mangled: (name, file)}:
    each concrete subprogram in the post-LTO object whose symbol the final ELF
    still defines, and everything DWARF records as inlined into one of them,
    at any depth. `file` is the DW_AT_decl_file of the subprogram, which says
    whose code it is: a standard-library generic instantiated on a kernel
    type is declared in the library, not in the kernel. Code the linker
    discarded is not counted."""
    live_syms = set(subprocess.run([tool("llvm-nm"), "--defined-only", "--format=just-symbols",
                                    elf], capture_output=True, text=True,
                                   check=True).stdout.split())
    proc = subprocess.Popen([which("llvm-dwarfdump"), "--debug-info", obj],
                            stdout=subprocess.PIPE, text=True, bufsize=1 << 20)
    decl = {}          # mangled -> (DW_AT_name, decl_file), from any subprogram DIE
    found = set()
    live_depth = None  # indentation of the live concrete subprogram we are inside
    cur = None

    def close(d):
        nonlocal live_depth
        if d is None:
            return
        tag, attrs, has_pc, indent = d["tag"], d["attrs"], d["pc"], d["indent"]
        ref = attrs.get("linkage_name") or attrs.get("abstract_origin") or attrs.get("specification")
        if tag == "subprogram" and attrs.get("linkage_name"):
            old = decl.get(attrs["linkage_name"], (None, None))
            decl[attrs["linkage_name"]] = (attrs.get("name") or old[0],
                                           attrs.get("decl_file") or old[1])
        if tag == "subprogram" and has_pc and ref and ref in live_syms:
            found.add(ref)
            live_depth = indent
        elif tag == "inlined_subroutine" and ref and live_depth is not None:
            found.add(ref)

    for line in proc.stdout:
        m = DIE.match(line)
        if m:
            close(cur)
            indent = len(m.group(1))
            if live_depth is not None and indent <= live_depth:
                live_depth = None
            cur = {"tag": m.group(2), "attrs": {}, "pc": False, "indent": indent}
            continue
        if cur is None:
            continue
        n = STR_ATTR.search(line)
        if n:
            cur["attrs"].setdefault(n.group(1), n.group(2))
        elif "DW_AT_low_pc" in line or "DW_AT_ranges" in line:
            cur["pc"] = True
    close(cur)
    proc.wait()
    return {m: decl.get(m, (None, None)) for m in found}


# ---------------------------------------------------------------- the tree

def module_of_source(rel):
    """src/a/b/c.rs -> a::b::c; src/a/b/mod.rs -> a::b."""
    if not rel.startswith("src/"):
        return None
    p = rel[len("src/"):-len(".rs")]
    parts = p.split("/")
    if parts[-1] in ("mod", "lib"):
        parts = parts[:-1]
    return "::".join(parts)


def kernel_sources(deps_file):
    text = open(deps_file).read().replace("\\\n", " ")
    first = text.split("\n", 1)[0]
    files = first.split(":", 1)[1].split()
    rels = set()
    for f in files:
        f = os.path.relpath(os.path.abspath(f), ROOT)
        if f.startswith("src/") and f.endswith(".rs"):
            rels.add(f)
    return sorted(rels)


LEAN_ROOT = os.path.join(ROOT, "verification", "extraction", "lean")
DEFINED_IN = defaultdict(set)   # Lean definition name -> the modules that define it
GAVE_UP = set()                 # (kernel file, fn) Aeneas named but wrote a hole for


def lean_module(path):
    rel = os.path.relpath(path, LEAN_ROOT)
    return rel[:-len(".lean")].replace(os.sep, ".")


def import_closure():
    """module -> every module it imports, directly or not, within the
    the Lean root of the extraction."""
    direct = {}
    for path in glob.glob(os.path.join(LEAN_ROOT, "**", "*.lean"), recursive=True):
        if "/.lake/" in path:
            continue
        text = open(path, encoding="utf-8").read()
        direct[lean_module(path)] = set(re.findall(r"^import\s+([\w.]+)", text, re.M))
    closed = {}

    def walk(m, seen):
        for i in direct.get(m, ()):
            if i not in seen:
                seen.add(i)
                walk(i, seen)
        return seen
    for m in direct:
        closed[m] = walk(m, {m})
    return closed


def extracted_functions():
    """(kernel file, fn) -> the Lean definition names Aeneas generated for it,
    read from every generated module doc comments and the `def` after each."""
    found = defaultdict(list)
    pat = re.compile(r"/-- \[([^\]]+)\]:\s*\n\s*Source: '([^']+)'[^\n]*?(?:\n[^\n]*?)*?-/\s*\n"
                     r"(?:@\[[^\]]*\]\s*\n)?(?:noncomputable |partial |private )*def\s+([^\s(:]+)")
    for path in glob.glob(os.path.join(ROOT, "verification", "extraction", "**", "*.lean"),
                          recursive=True):
        if "/.lake/" in path:
            continue
        try:
            text = open(path, encoding="utf-8").read()
        except OSError:
            continue
        if "AUTOMATICALLY GENERATED BY AENEAS" not in text[:200]:
            continue
        for m in pat.finditer(text):
            name, src, lean = m.groups()
            nxt = re.search(r"\n(?:/--|@\[|(?:noncomputable |partial |private )*def\b|end\b)", text[m.end():])
            body = text[m.end():m.end() + nxt.start()] if nxt else text[m.end():]
            if "library/" in src or src.startswith("/rustc"):
                continue  # the core of Rust and alloc, modelled by Aeneas, not kernel code
            norm = os.path.normpath(src)
            i = norm.rfind("src/")
            if i < 0:
                continue
            rel = norm[i:]
            if rel == "src/lib.rs" and "../" not in src:
                continue  # the forwarding wrapper of the crate
            fn = re.split(r"::|\.", name)[-1]
            # Aeneas writes `sorry` for a body, or part of one, it could not
            # translate: the function is named in the output but its code is
            # not all there, so it is a hole, never an extracted function.
            if holes.holes(body):
                GAVE_UP.add((rel, fn))
                continue
            found[(rel, fn)].append(lean)
            DEFINED_IN[lean].add(lean_module(path))
    return found


def wrapper_names():
    """method Lean name -> the crate-root wrappers proved equal to it by rfl."""
    out = defaultdict(set)
    pat = re.compile(r"theorem the_\w+_wrapper_is_its_method[^\n]*\n\s*([\w.]+)[^=\n]*=\s*([\w.]+)")
    for path in refinement_files():
        for w, m in pat.findall(open(path, encoding="utf-8").read()):
            out[m].add(w)
    # A crate-root wrapper whose whole body is one call to the method, read
    # straight from the generated code: a theorem about it is about the method.
    wrap = re.compile(r"Source: 'src/lib\.rs'[^\n]*(?:\n[^\n]*?)*?-/\s*\n(?:@\[[^\]]*\]\s*\n)?"
                      r"def\s+([\w.]+)\s*((?:\([^)]*\)\s*)*):[^:]*?:=\s*(?:do\s*)?([\w.]+)((?:\s+[\w.]+)*)\s*\n\s*\n")
    for path in glob.glob(os.path.join(ROOT, "verification", "extraction", "lean", "**", "*.lean"),
                          recursive=True):
        if "/.lake/" in path:
            continue
        text = open(path, encoding="utf-8").read()
        if "AUTOMATICALLY GENERATED BY AENEAS" not in text[:200]:
            continue
        for w, params, m, args in wrap.findall(text):
            names = re.findall(r"\((\w+)\s*:", params)
            if m != w and "." in m and args.split() == names:
                out[m].add(w)
    return out


def names_hit(names, blob):
    for n in names:
        if re.search(r"(?<![\w.])" + re.escape(n) + r"(?![\w])", blob):
            return True
    return False


def refinement_files():
    out = []
    for path in glob.glob(os.path.join(ROOT, "verification", "extraction", "lean", "**",
                                       "*.lean"), recursive=True):
        if "/.lake/" in path:
            continue
        if "Refinement" in os.path.basename(path) or "Complete" in os.path.basename(path):
            out.append(path)
    return out


def property_texts():
    """The statements of the Refinement modules' theorems, without their proofs
    and without the generated wrapper floor. A function counts only when a
    theorem states something about it: a name that appears in a tactic, such as
    a closure the prover unfolds, is not a theorem about that function."""
    scratch = []
    for path in refinement_files():
        text = open(path, encoding="utf-8").read()
        text = re.sub(r"theorem the_\w+_wrapper_is_its_method[^\n]*\n[^\n]*:= rfl\n?", "", text)
        # `open NS renaming a → b` lets a statement name NS.a as b
        alias = {}
        for m in re.finditer(r"^open\s+([\w.]+)\s+renaming\s+(.*?)(?:\n\s*\n|\Z)", text, re.S | re.M):
            for a, b in re.findall(r"([\w.]+)\s*→\s*(\w+)", m.group(2)):
                alias[b] = m.group(1) + "." + a
        for m in re.finditer(r"^(?:@\[[^\]]*\]\s*)?(?:private )?theorem\s.*?:=", text, re.S | re.M):
            stmt = m.group(0)
            if alias:
                stmt = re.sub(r"(?<![\w.])(" + "|".join(map(re.escape, alias)) + r")(?![\w.])",
                              lambda x: alias[x.group(1)], stmt)
            scratch.append((lean_module(path), stmt))
    return scratch


def formal_files():
    out = []
    for path in refinement_files():
        text = open(path, encoding="utf-8").read()
        if re.search(r"^import Formal", text, re.M):
            out.append(path)
    return out


def tested_files():
    """Kernel files #[path]-included into a *_proofs crate."""
    rels = set()
    roots = glob.glob(os.path.join(ROOT, "userland", "*_proofs")) + \
        glob.glob(os.path.join(ROOT, "nonos-bootloader", "*_proofs"))
    for root in roots:
        for path in glob.glob(os.path.join(root, "**", "*.rs"), recursive=True):
            try:
                text = open(path, encoding="utf-8").read()
            except OSError:
                continue
            for m in re.finditer(r'#\[path\s*=\s*"([^"]+)"\]', text):
                target = os.path.normpath(os.path.join(os.path.dirname(path), m.group(1)))
                rel = os.path.relpath(target, ROOT)
                if rel.startswith("src/"):
                    rels.add(rel)
    return rels


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


UNSAFE_PATTERNS = [
    ("unsafe block", re.compile(r"\bunsafe\s*\{")),
    ("unsafe fn", re.compile(r"\bunsafe\s+(?:extern\s+\"[^\"]*\"\s+)?fn\b")),
    ("unsafe impl", re.compile(r"\bunsafe\s+impl\b")),
    ("asm!", re.compile(r"(?<![\w_])asm!\s*\(")),
    ("global_asm!", re.compile(r"\bglobal_asm!\s*\(")),
    ("naked_asm!", re.compile(r"\bnaked_asm!\s*\(")),
]


def unsafe_sites(sources):
    sites = []
    for rel in sources:
        try:
            text = strip_comments(open(os.path.join(ROOT, rel), encoding="utf-8").read())
        except OSError:
            continue
        for kind, pat in UNSAFE_PATTERNS:
            for m in pat.finditer(text):
                line = text.count("\n", 0, m.start()) + 1
                sites.append({"file": rel, "line": line, "kind": kind})
    return sites


def assumptions():
    rows = []
    # The register and its topic pages, verification/assumptions/*.md.
    pages = [os.path.join(ROOT, "verification", "ASSUMPTIONS.md")]
    topic = os.path.join(ROOT, "verification", "assumptions")
    if os.path.isdir(topic):
        pages += sorted(os.path.join(topic, f) for f in os.listdir(topic) if f.endswith(".md"))
    for page in pages:
        for line in open(page, encoding="utf-8"):
            m = re.match(r"^\| `([^`]+)` \| ([a-z-]+) \| (.*) \|\s*$", line)
            if m:
                rows.append({"id": m.group(1), "kind": m.group(2), "what": m.group(3)})
    return rows


# ---------------------------------------------------------------- report

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--elf", required=True)
    ap.add_argument("--deps", required=True)
    ap.add_argument("--dwarf-obj", help="the post-LTO object of rustc, same commit, built "
                    "with debug info and -C save-temps (the linker script discards .debug*)")
    ap.add_argument("--dwarf-image", help="the ELF that build linked from that object; its "
                    "symbols decide which concrete functions survived the link")
    ap.add_argument("--commit", help="the commit the image was built from; HEAD by default, "
                    "which a tree with tracked changes refuses")
    ap.add_argument("--image", default="release profile (`opt-level 3`, fat LTO, one codegen unit)",
                    help="how the image was built, as the report states it")
    ap.add_argument("--out", default=os.path.join(ROOT, "formal", "SCOREBOARD.md"))
    ap.add_argument("--json", default=os.path.join(ROOT, "formal", "scoreboard.json"))
    a = ap.parse_args()
    if not a.commit:
        git = ["git", "-C", ROOT]
        if subprocess.run(git + ["status", "--porcelain", "--untracked-files=no"],
                          capture_output=True, text=True, check=True).stdout:
            sys.exit("scoreboard: tracked changes in the tree; commit them or pass --commit")
        a.commit = subprocess.run(git + ["rev-parse", "HEAD"], capture_output=True,
                                  text=True, check=True).stdout.strip()

    status = json.load(open(STATUS_FILE)) if os.path.exists(STATUS_FILE) else {}

    syms = image_functions(a.elf)
    syms_set = set(syms)
    sources = kernel_sources(a.deps)
    src_mods = {module_of_source(r): r for r in sources}

    def file_of_module(mod):
        m = mod
        while m and m not in src_mods:
            m = m.rsplit("::", 1)[0] if "::" in m else ""
        return src_mods.get(m)

    by_crate = Counter()
    own = {}          # (kernel file, fn) -> one name it is known by
    out_of_line = set()
    for sym in syms:
        sp = split_symbol(sym)
        if sp is None:
            by_crate["(not a Rust path)"] += 1
            continue
        crate, mod, ty, fn = sp
        by_crate[crate] += 1
        if crate == KERNEL_CRATE:
            f = file_of_module(mod)
            if f:
                own.setdefault((f, fn), sym)
                out_of_line.add((f, fn))
    dwarf_total = None
    dwarf_own = None
    if a.dwarf_obj:
        found = dwarf_functions(a.dwarf_obj, a.dwarf_image or a.elf)
        dwarf_total = len(found)
        dem = demangle(sorted(found))
        keys = set()
        kroot = os.path.join(ROOT, "src") + os.sep
        for mangled, (name, decl) in found.items():
            if not name or not decl or not decl.startswith(kroot):
                continue  # declared outside the src/ of the kernel: library code
            key = (os.path.relpath(decl, ROOT), name)
            keys.add(key)
            own.setdefault(key, dem.get(mangled, mangled))
        dwarf_own = len(keys)

    extracted = extracted_functions()
    # A function translated whole in one crate and holed in another is
    # extracted; only one with no whole translation anywhere is a hole.
    gave_up = [{"file": f, "fn": n} for f, n in sorted(GAVE_UP) if (f, n) not in extracted]
    wrappers = wrapper_names()
    lean_names = {k: set(v) | set().union(*[wrappers.get(n, set()) for n in v])
                  for k, v in extracted.items()}
    # A theorem counts for a function only when its module imports, directly or
    # not, the module that defines it. Matching by name alone credited a
    # function with a theorem about another of the same Lean name.
    closure = import_closure()
    by_module = defaultdict(list)
    for mod, stmt in property_texts():
        by_module[mod].append(stmt)
    prop_blobs = {m: "\n".join(v) for m, v in by_module.items()}
    formal_blobs = {lean_module(f): open(f, encoding="utf-8").read() for f in formal_files()}
    # A module that imports formal/ only through another module is tied too,
    # but only by a theorem whose own statement names the formal/ model next
    # to the function: importing the model is not stating anything about it.
    for mod, stmts in by_module.items():
        if mod in formal_blobs or not any(i.startswith("Formal") for i in closure.get(mod, ())):
            continue
        tied = [s for s in stmts if re.search(r"(?<![\w.])Formal\.", s)]
        if tied:
            formal_blobs[mod] = "\n".join(tied)

    def hit(names, blobs):
        homes = set().union(*[DEFINED_IN.get(n, set()) for n in names])
        for m, blob in blobs.items():
            if homes & closure.get(m, {m}) and names_hit(names, blob):
                return True
        return False
    prop_hits = {k for k, ns in lean_names.items() if hit(ns, prop_blobs)}
    formal_hits = {k for k, ns in lean_names.items() if hit(ns, formal_blobs)}
    tested = tested_files()

    tiers = Counter()
    rows = []
    for key in sorted(own):
        file, fn = key
        if key in extracted:
            tier = "formal" if key in formal_hits else (
                "property" if key in prop_hits else "extracted")
        elif file in tested:
            tier = "tested"
        else:
            tier = "none"
        tiers[tier] += 1
        rows.append({"file": file, "fn": fn, "tier": tier, "name": own[key]})

    # Every extracted function, against the files the image was compiled from:
    # one whose file is not compiled in is a proof of code that does not run.
    src_set = set(sources)
    ext_live, ext_dead = [], []
    for (f, fn), names in sorted(extracted.items()):
        (ext_live if f in src_set else ext_dead).append(
            {"file": f, "fn": fn, "lean": sorted(names)[0]})

    # A theorem about a function with no code in this image covers no
    # instruction that runs; it is listed, not counted.
    proved_absent = [{"file": f, "fn": fn} for (f, fn) in sorted(prop_hits | formal_hits)
                     if (f, fn) not in own]
    # A name that appears in src/ only where a function of that name is
    # defined has no caller in any build: dead code, not code of another
    # feature set. A name used elsewhere may still be that of another function.
    uses, defs = Counter(), Counter()
    for path in glob.glob(os.path.join(ROOT, "src", "**", "*.rs"), recursive=True):
        text = re.sub(r"//[^\n]*", "", open(path, encoding="utf-8", errors="replace").read())
        uses.update(re.findall(r"\b([a-z_][a-z0-9_]*)\b", text))
        defs.update(re.findall(r"\bfn\s+([a-z_][a-z0-9_]*)", text))
    derived = {"clone", "clone_from", "eq", "ne", "assert_fields_are_eq", "fmt", "hash",
               "default", "partial_cmp", "cmp", "lt", "le", "gt", "ge",
               "call", "call_mut", "call_once"}  # and a closure is called by its trait
    for p in proved_absent:
        # a derive writes its methods without naming them in the source
        p["no_caller_in_src"] = p["fn"] not in derived and uses[p["fn"]] <= defs[p["fn"]]

    sites = unsafe_sites(sources)
    for site in sites:
        key = f"{site['file']}:{site['line']}"
        site["status"] = status.get("unsafe", {}).get(key, "assumed")
    site_kinds = Counter(s["kind"] for s in sites)
    site_status = Counter(s["status"] for s in sites)

    asm_files = sorted({os.path.relpath(os.path.abspath(f), ROOT)
                        for f in open(a.deps).read().replace("\\\n", " ").split()
                        if f.endswith((".S", ".s", ".asm"))})

    assum = assumptions()
    assum_kinds = Counter(r["kind"] for r in assum)

    kernel_open = []
    for key, what in KERNEL_OPEN:
        thm = status.get("kernel", {}).get(key)
        kernel_open.append({"assumption": key, "verified_kernels": what,
                     "nonos": f"closed by {thm}" if thm else "open"})

    own_total = len(own)
    report = {
        "commit": a.commit,
        "image": {"function_symbols": len(syms), "by_crate": dict(by_crate.most_common()),
                  "kernel_crate_functions": own_total,
                  "dwarf_subprograms": dwarf_total, "dwarf_kernel_functions": dwarf_own,
                  "source_files": len(sources)},
        "kernel_functions_by_tier": dict(tiers),
        "extracted": {"in_compiled_files": len(ext_live), "in_files_not_compiled": len(ext_dead),
                      "with_code_in_image": sum(1 for e in ext_live if (e["file"], e["fn"]) in own),
                      "not_compiled": ext_dead},
        "proved_not_in_image": proved_absent,
        "not_extracted_holes": gave_up,
        "spec_refined": 0,
        "unsafe_and_asm": {"by_kind": dict(site_kinds), "by_status": dict(site_status),
                           "assembly_files": asm_files, "sites": sites},
        "assumptions": {"by_kind": dict(assum_kinds), "rows": assum},
        "kernel_open_assumptions": kernel_open,
        "functions": rows,
    }
    with open(a.json, "w") as f:
        json.dump(report, f, indent=1, sort_keys=True)
        f.write("\n")

    def pct(n, d):
        return f"{100.0 * n / d:.1f}%" if d else "n/a"

    L = []
    L.append("# Verification scoreboard")
    L.append("")
    L.append("Generated by `formal/scripts/scoreboard.py` from a built kernel image. "
             "Do not edit by hand; the numbers come from the symbol table of the ELF, the "
             "dep-info file rustc wrote for it, and the proof trees.")
    L.append("")
    L.append(f"Commit: `{a.commit}`. Image: x86_64, {a.image}, default features "
             "(`microkernel-core`).")
    L.append("")
    L.append("## The image")
    L.append("")
    L.append(f"- Function symbols in the ELF: **{len(syms)}**")
    for crate, n in by_crate.most_common(12):
        L.append(f"  - `{crate}`: {n}")
    L.append(f"- Distinct NØNOS functions (file, name) with an out-of-line symbol: "
             f"**{len(out_of_line)}**")
    if dwarf_own is not None:
        L.append(f"- Counting inlined copies (DWARF of the post-LTO object of the rustc, same commit, "
                 f"kept only where the containing function survives the link): "
                 f"**{dwarf_own}** NØNOS functions, {dwarf_total} subprograms in all. "
                 f"The tiers below range over the union, **{own_total}** functions.")
    else:
        L.append("- Inlined functions are not in this count: fat LTO at `opt-level 3` folds "
                 "many small functions into their callers, and their code runs there. "
                 "A `--dwarf-obj` run counts them.")
    L.append(f"- Source files compiled into it: **{len(sources)}**")
    L.append("")
    L.append("## NØNOS functions in the image, by the strongest evidence")
    L.append("")
    L.append("| Tier | Functions | Share |")
    L.append("|---|---:|---:|")
    L.append(f"| Refined to a whole-kernel abstract specification | 0 | 0.0% |")
    for tier, label in [("formal", "Extracted, tied by a theorem to the formal/ model"),
                        ("property", "Extracted, with a property theorem"),
                        ("extracted", "Extracted, no property theorem"),
                        ("tested", "Not extracted; its file is in a test or Kani crate"),
                        ("none", "No evidence")]:
        L.append(f"| {label} | {tiers[tier]} | {pct(tiers[tier], own_total)} |")
    L.append("")
    L.append("There is no whole-kernel specification. `formal/Formal/Cap` "
             "specifies the capability core; a core function whose theorem states it "
             "refines a `Formal.Cap` step is in the second row.")
    L.append("")
    L.append("## Extracted functions against the image")
    L.append("")
    L.append(f"- Distinct extracted kernel functions (file, name): "
             f"**{len(ext_live) + len(ext_dead)}**")
    in_image = [e for e in ext_live if (e["file"], e["fn"]) in own]
    L.append(f"- In a file compiled into this image: **{len(ext_live)}**")
    L.append(f"  - with code in the image (out-of-line, or inlined into a function that "
             f"survives the link): **{len(in_image)}**")
    L.append(f"  - with no code in the image: **{len(ext_live) - len(in_image)}**. Nothing "
             f"reachable calls them, or the optimiser folded every call to nothing. Either "
             f"way, no instruction in this image is covered by their proofs."
             + ("" if a.dwarf_obj else " (Measured without --dwarf-obj, so inlined calls "
                "are missed; run it with the post-LTO object.)"))
    L.append(f"- Functions a theorem states something about but with no code in this image: "
             f"**{len(proved_absent)}**. They are not counted in any tier above. Each is "
             f"dead code here, a derived method the compiler erased, or code of another "
             f"architecture; the list is `proved_not_in_image` in scoreboard.json. "
             f"{sum(1 for p in proved_absent if p['no_caller_in_src'])} of them have no "
             f"caller anywhere in the kernel `src/`, in any build (a test outside `src/` may "
             f"still call one): kernel code with nothing to run it, to remove.")
    other_arch = [d for d in ext_dead if d["file"] and re.match(
        r"src/arch/(aarch64|riscv64)/|src/arch/paging/descriptor/(aarch64|unsupported)", d["file"])]
    unmapped = [d for d in ext_dead if not d["file"]]
    other = len(ext_dead) - len(other_arch) - len(unmapped)
    L.append(f"- In a file not compiled into this image: **{len(ext_dead)}**. Of these, "
             f"{len(other_arch)} are aarch64 or riscv64 code, {other} are in files another "
             f"feature set or architecture compiles instead (`*_absent.rs`, `unsupported.rs`, "
             f"benches), and {unmapped and len(unmapped) or 0} name a module the matcher could "
             f"not place in `src/`. Whether any of them runs in no image at all is decided only "
             f"by building every target and profile, so none is counted as running.")
    if ext_dead:
        dead_files = Counter(str(d["file"]) for d in ext_dead)
        L.append("")
        L.append("| File not compiled in | Extracted functions |")
        L.append("|---|---:|")
        for f, n in dead_files.most_common(25):
            L.append(f"| `{f}` | {n} |")
        if len(dead_files) > 25:
            L.append(f"| … {len(dead_files) - 25} more files (see scoreboard.json) | |")
    L.append("")
    L.append("## Not extracted: bodies Aeneas could not translate")
    L.append("")
    L.append(f"- Functions Aeneas named but wrote, in whole or in part, as `sorry`: "
             f"**{len(gave_up)}**. Each is counted as a hole, in no tier above, and no "
             f"theorem over it closes (the axiom profile rejects `sorryAx`). The list may "
             f"only shrink: `verification/extraction/proof-holes.txt`, held by "
             f"`tools/ratchets/proof_holes.py`.")
    if gave_up:
        L.append("")
        L.append("| File | Not extracted: Aeneas gave up on |")
        L.append("|---|---|")
        for g in gave_up:
            L.append(f"| `{g['file']}` | `{g['fn']}` |")
    L.append("")
    L.append("## unsafe and assembly")
    L.append("")
    L.append("| Kind | Sites |")
    L.append("|---|---:|")
    for kind, _ in UNSAFE_PATTERNS:
        L.append(f"| `{kind}` | {site_kinds.get(kind, 0)} |")
    L.append("")
    L.append("By status: " + ", ".join(f"{k} {v}" for k, v in sorted(site_status.items())) +
             ". A site is `assumed` until `formal/scoreboard-status.json` names the theorem "
             "or model that covers it.")
    if asm_files:
        L.append("")
        L.append("Assembly files: " + ", ".join(f"`{f}`" for f in asm_files))
    L.append("")
    L.append("## Assumptions (`verification/ASSUMPTIONS.md`)")
    L.append("")
    L.append("| Kind | Rows |")
    L.append("|---|---:|")
    for k, n in sorted(assum_kinds.items()):
        L.append(f"| `{k}` | {n} |")
    L.append("")
    L.append(f"`lean-axiom` rows are declarations Aeneas left opaque, so they are Lean axioms "
             f"beyond the standard three: each is a hole by the standard-axioms-only rule.")
    L.append("")
    L.append("## Open assumptions of verified kernels, and whether NØNOS closes them")
    L.append("")
    L.append("| Assumption | Verified kernels | NØNOS |")
    L.append("|---|---|---|")
    for r in kernel_open:
        L.append(f"| {r['assumption']} | {r['verified_kernels']} | {r['nonos']} |")
    L.append("")
    with open(a.out, "w") as f:
        f.write("\n".join(L))


if __name__ == "__main__":
    main()
