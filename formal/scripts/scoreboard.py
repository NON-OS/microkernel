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
#   sources     the files rustc compiled into it (cargo's dep-info .d file)
#   unsafe/asm  every unsafe block, unsafe fn, unsafe impl and asm macro in
#               those files
#   assumptions every row of verification/ASSUMPTIONS.md, by kind
#
# The numerators come from the proof trees:
#   extracted   an Aeneas definition whose Source: line names the function's
#               file and whose name ends in the function's name
#   property    extracted, and named by a theorem in a *Refinement*.lean module
#               other than the generated "wrapper is its method" floor
#   formal      extracted, and named in a module that imports formal/
#   spec        refined to a whole-kernel abstract specification: none exists
#               yet, and the count says so rather than borrowing another tier
#   tested      the function's file is included by #[path] into a *_proofs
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

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
KERNEL_CRATE = "nonos_kernel"
STATUS_FILE = os.path.join(ROOT, "formal", "scoreboard-status.json")

# seL4's open assumptions (docs.sel4.systems verified-configurations.md,
# 2026-10-24; sel4.systems/Verification/assumptions.html, 2026-08-28) and the
# theorem, if any, by which NONOS closes each. A row moves to "closed" only by
# naming a theorem that exists, is bound to running code and has a standard
# axiom closure; scoreboard-status.json carries that name.
SEL4_OPEN = [
    ("multicore", "seL4's verified configurations pin KernelMaxNumNodes 1"),
    ("dma-without-iommu", "seL4 assumes the CPU and MMU are the only memory masters"),
    ("boot-code", "about 1,200 lines of seL4 boot code are unverified"),
    ("hand-written-assembly", "about 340 lines of ARM assembly are assumed"),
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
            # a primitive or foreign self type: own it by the trait's crate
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
NAMED = re.compile(r'DW_AT_(linkage_name|abstract_origin|specification)\s+\((?:0x[0-9a-f]+ )?"([^"]+)"\)')


def dwarf_functions(obj, elf):
    """Mangled names of every function with code in the linked image: each
    concrete subprogram in the post-LTO object whose symbol the final ELF
    still defines, and everything DWARF records as inlined into one of them,
    at any depth. Code the linker discarded is not counted."""
    live_syms = set(subprocess.run([tool("llvm-nm"), "--defined-only", "--format=just-symbols",
                                    elf], capture_output=True, text=True,
                                   check=True).stdout.split())
    proc = subprocess.Popen([which("llvm-dwarfdump"), "--debug-info", obj],
                            stdout=subprocess.PIPE, text=True, bufsize=1 << 20)
    found = set()
    live_depth = None  # indentation of the live concrete subprogram we are inside
    cur = None         # (indent, tag, name, has_pc)

    def close(d):
        nonlocal live_depth
        if d is None:
            return
        indent, tag, name, has_pc = d
        if tag == "subprogram" and has_pc and name and name in live_syms:
            found.add(name)
            live_depth = indent
        elif tag == "inlined_subroutine" and name and live_depth is not None:
            found.add(name)

    for line in proc.stdout:
        m = DIE.match(line)
        if m:
            close(cur)
            indent = len(m.group(1))
            if live_depth is not None and indent <= live_depth:
                live_depth = None
            cur = [indent, m.group(2), None, False]
            continue
        if cur is None:
            continue
        n = NAMED.search(line)
        if n and (cur[2] is None or n.group(1) == "linkage_name"):
            cur[2] = n.group(2)
        elif "DW_AT_low_pc" in line or "DW_AT_ranges" in line:
            cur[3] = True
    close(cur)
    proc.wait()
    return found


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


def extracted_functions():
    """(module, fn) -> list of Lean names, from every generated Aeneas module."""
    found = defaultdict(list)
    pat = re.compile(r"/-- \[([^\]]+)\]:\s*\n\s*Source: '([^']+)'")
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
        for name, src in pat.findall(text):
            if "library/" in src or src.startswith("/rustc"):
                continue  # Rust's own core and alloc, modelled by Aeneas, not kernel code
            norm = os.path.normpath(src)
            i = norm.rfind("src/")
            if i < 0:
                continue
            rel = norm[i:]
            if rel == "src/lib.rs" and "../" not in src:
                continue  # the crate's own forwarding wrapper
            mod = module_of_source(rel)
            fn = re.split(r"::|\.", name)[-1]
            if mod is not None:
                found[(mod, fn)].append(name)
    return found


def lean_mentions(pattern_files, names_by_key):
    """Keys whose extracted Lean names appear in the given files."""
    hits = set()
    texts = []
    for path in pattern_files:
        try:
            texts.append(open(path, encoding="utf-8").read())
        except OSError:
            pass
    blob = "\n".join(texts)
    for key, names in names_by_key.items():
        for n in names:
            short = n.split("::", 1)[1].replace("::", ".") if "::" in n else n
            if short and re.search(r"(?<![\w.])" + re.escape(short) + r"(?![\w])", blob):
                hits.add(key)
                break
    return hits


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
    """Refinement modules' text with the generated wrapper floor removed."""
    scratch = []
    for path in refinement_files():
        text = open(path, encoding="utf-8").read()
        text = re.sub(r"theorem the_\w+_wrapper_is_its_method[^\n]*\n[^\n]*:= rfl\n?", "", text)
        text = re.sub(r"#print axioms[^\n]*\n", "", text)
        scratch.append(text)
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
    for line in open(os.path.join(ROOT, "verification", "ASSUMPTIONS.md"), encoding="utf-8"):
        m = re.match(r"^\| `([^`]+)` \| ([a-z-]+) \| (.*) \|\s*$", line)
        if m:
            rows.append({"id": m.group(1), "kind": m.group(2), "what": m.group(3)})
    return rows


# ---------------------------------------------------------------- report

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--elf", required=True)
    ap.add_argument("--deps", required=True)
    ap.add_argument("--dwarf-obj", help="rustc's post-LTO object of the same commit, built "
                    "with debug info and -C save-temps (the linker script discards .debug*)")
    ap.add_argument("--dwarf-image", help="the ELF that build linked from that object; its "
                    "symbols decide which concrete functions survived the link")
    ap.add_argument("--commit", default="")
    ap.add_argument("--out", default=os.path.join(ROOT, "formal", "SCOREBOARD.md"))
    ap.add_argument("--json", default=os.path.join(ROOT, "formal", "scoreboard.json"))
    a = ap.parse_args()

    status = json.load(open(STATUS_FILE)) if os.path.exists(STATUS_FILE) else {}

    syms = image_functions(a.elf)
    syms_set = set(syms)
    by_crate = Counter()
    own = {}  # (module, fn) -> one demangled symbol
    for s in syms:
        sp = split_symbol(s)
        if sp is None:
            by_crate["(not a Rust path)"] += 1
            continue
        crate, mod, ty, fn = sp
        by_crate[crate] += 1
        if crate == KERNEL_CRATE:
            own.setdefault((mod, fn), s)
    dwarf_total = None
    dwarf_own = None
    if a.dwarf_obj:
        names = sorted(dwarf_functions(a.dwarf_obj, a.dwarf_image or a.elf))
        dem = list(demangle(names).values())
        dwarf_total = len(dem)
        keys = set()
        for d in dem:
            sp = split_symbol(d)
            if sp and sp[0] == KERNEL_CRATE:
                keys.add((sp[1], sp[3]))
                own.setdefault((sp[1], sp[3]), d)
        dwarf_own = len(keys)

    sources = kernel_sources(a.deps)
    src_mods = {module_of_source(r): r for r in sources}

    extracted = extracted_functions()
    prop_blob = property_texts()
    prop_hits = set()
    if prop_blob:
        blob = "\n".join(prop_blob)
        for key, names in extracted.items():
            for n in names:
                short = n.split("::", 1)[1].replace("::", ".") if "::" in n else n
                if re.search(r"(?<![\w.])" + re.escape(short) + r"(?![\w])", blob):
                    prop_hits.add(key)
                    break
    formal_hits = lean_mentions(formal_files(), extracted)
    tested = tested_files()

    tiers = Counter()
    rows = []
    for key in sorted(own):
        mod, fn = key
        file = src_mods.get(mod)
        if file is None:
            # a function in a nested module or a file module of a parent
            m = mod
            while m and m not in src_mods:
                m = m.rsplit("::", 1)[0] if "::" in m else ""
            file = src_mods.get(m)
        if key in extracted:
            tier = "property" if key in prop_hits else "extracted"
            if key in formal_hits:
                tier = "formal"
        elif file in tested:
            tier = "tested"
        else:
            tier = "none"
        tiers[tier] += 1
        rows.append({"module": mod, "fn": fn, "file": file, "tier": tier})

    # Every extracted function, against the files the image was compiled from:
    # one whose file is not compiled in is a proof of code that does not run.
    src_set = set(sources)
    mod_to_file = {module_of_source(r): r for r in glob.glob("src/**/*.rs", root_dir=ROOT,
                                                              recursive=True)}
    ext_live, ext_dead = [], []
    for (mod, fn), names in sorted(extracted.items()):
        f = mod_to_file.get(mod)
        (ext_live if f in src_set else ext_dead).append(
            {"module": mod, "fn": fn, "file": f, "lean": names[0]})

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

    sel4 = []
    for key, what in SEL4_OPEN:
        thm = status.get("sel4", {}).get(key)
        sel4.append({"assumption": key, "seL4": what,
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
                      "with_code_in_image": sum(1 for e in ext_live if (e["module"], e["fn"]) in own),
                      "not_compiled": ext_dead},
        "spec_refined": 0,
        "unsafe_and_asm": {"by_kind": dict(site_kinds), "by_status": dict(site_status),
                           "assembly_files": asm_files, "sites": sites},
        "assumptions": {"by_kind": dict(assum_kinds), "rows": assum},
        "sel4_open_assumptions": sel4,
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
             "Do not edit by hand; the numbers come from the ELF's symbol table, the "
             "dep-info file rustc wrote for it, and the proof trees.")
    L.append("")
    if a.commit:
        L.append(f"Commit: `{a.commit}`. Image: x86_64, release profile (`opt-level 3`, "
                 "fat LTO, one codegen unit), default features (`microkernel-core`).")
        L.append("")
    L.append("## The image")
    L.append("")
    L.append(f"- Function symbols in the ELF: **{len(syms)}**")
    for crate, n in by_crate.most_common(12):
        L.append(f"  - `{crate}`: {n}")
    L.append(f"- Distinct NØNOS functions (module, name) with an out-of-line symbol: "
             f"**{len(set(k for k in own if own[k] in syms_set))}**")
    if dwarf_own is not None:
        L.append(f"- Counting inlined copies (DWARF of rustc's post-LTO object, same commit, "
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
                        ("extracted", "Extracted, wrapper theorem only"),
                        ("tested", "Not extracted; its file is in a test or Kani crate"),
                        ("none", "No evidence")]:
        L.append(f"| {label} | {tiers[tier]} | {pct(tiers[tier], own_total)} |")
    L.append("")
    L.append("A whole-kernel specification does not exist yet. `formal/Formal/Cap` "
             "specifies the target capability core, which is not in the image.")
    L.append("")
    L.append("## Extracted functions against the image")
    L.append("")
    L.append(f"- Distinct extracted kernel functions (module, name): "
             f"**{len(ext_live) + len(ext_dead)}**")
    in_image = [e for e in ext_live if (e["module"], e["fn"]) in own]
    L.append(f"- In a file compiled into this image: **{len(ext_live)}**")
    L.append(f"  - with code in the image (out-of-line, or inlined into a function that "
             f"survives the link): **{len(in_image)}**")
    L.append(f"  - with no code in the image: **{len(ext_live) - len(in_image)}**. Nothing "
             f"reachable calls them, or the optimiser folded every call to nothing. Either "
             f"way, no instruction in this image is covered by their proofs."
             + ("" if a.dwarf_obj else " (Measured without --dwarf-obj, so inlined calls "
                "are missed; run it with the post-LTO object.)"))
    other_arch = [d for d in ext_dead if d["file"] and re.match(
        r"src/arch/(aarch64|riscv64)/|src/arch/paging/descriptor/(aarch64|unsupported)", d["file"])]
    unmapped = [d for d in ext_dead if not d["file"]]
    other = len(ext_dead) - len(other_arch) - len(unmapped)
    L.append(f"- In a file not compiled into this image: **{len(ext_dead)}**. Of these, "
             f"{len(other_arch)} are aarch64 or riscv64 code, {other} are in files another "
             f"feature set or architecture compiles instead (`*_absent.rs`, `unsupported.rs`, "
             f"benches), and {unmapped and len(unmapped) or 0} name a module the matcher could "
             f"not place in `src/`. Whether any of them runs in no image at all is decided only "
             f"by building every target and profile; until then none is counted as running.")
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
    L.append("## seL4's open assumptions, and whether NØNOS closes them")
    L.append("")
    L.append("| Assumption | seL4 | NØNOS |")
    L.append("|---|---|---|")
    for r in sel4:
        L.append(f"| {r['assumption']} | {r['seL4']} | {r['nonos']} |")
    L.append("")
    with open(a.out, "w") as f:
        f.write("\n".join(L))


if __name__ == "__main__":
    main()
