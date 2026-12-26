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
"""The source of every copyleft part the image ships, in one directory.

A part of beside.json whose licence names the GPL, LGPL or AGPL and that the
image carries goes into the programs its `ships` names. Each program is
built by one recipe of tools/linux-userland, and the recipe's pins in
tools/nix/userland.nix are every source tarball and patch the build reads,
so the whole of each such program is gathered, not only the copyleft part:

    OUT/sources/      each pinned file, by the base name of its URL, held
                      to the sha256 of tools/nix/sources.txt
    OUT/build/        the scripts that build those programs from them, at
                      their paths in the tree
    OUT/manifest.json each part, its licence, the programs and recipes it
                      reaches, and each source with its URL and sha256
    OUT/SHA256SUMS    every file above, for `sha256sum -c`

    python3 -m nonos_sbom.copyleft_sources --plan
    python3 -m nonos_sbom.copyleft_sources OUT [--cache DIR]
    python3 -m nonos_sbom.copyleft_sources --verify OUT

--plan reads the tree alone and fails when a copyleft part reaches a
program no recipe builds, a recipe that does not pin the part, a pin that
sources.txt lacks, or a recipe that fetches a source its pins do not name.
OUT fetches into the cache tools/nonos-linux-userland-build keeps
(NONOS_SRC_CACHE, default target/src-cache), writes the directory and then
verifies it; --verify checks a directory already written against the tree:
every source and script present with the right bytes, nothing more."""

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
BESIDE = "tools/nonos_sbom/beside.json"
SOURCES = "tools/nix/sources.txt"
USERLAND_NIX = "tools/nix/userland.nix"
LICENCES = "tools/linux-userland/licences.txt"
RECIPES = "tools/linux-userland"
# The scripts every recipe runs under: the driver, the pinned compiler it
# asks for, the pins, the recipes' inputs in the flake, the licence list and
# the make file that installs the outputs into the store.
# They are copied, never run here, so they are listed as one text.
DRIVER = """
    tools/nonos-linux-userland-build tools/nonos-zig
    tools/nix/sources.txt tools/nix/userland.nix tools/linux-userland/licences.txt
    userland/linux_userland/Userland.mk
""".split()
# Kinds the image carries; a build tool and a part not in the image are not
# distributed with it.
SHIPPED = ("program", "data", "firmware")
COPYLEFT = re.compile(r"^[AL]?GPL-")
TOKEN = re.compile(r"[^\s()]+")
LIST = re.compile(r'\[((?:\s*"[^"]*")*)\s*\]')
MAPPED = re.compile(r'map \(n: "([^"$]*)\$\{toString n\}"\) \[([\d\s]*)\]')
FETCH = re.compile(r'\bfetch "?([A-Za-z0-9][A-Za-z0-9._-]*)"?\)')
FUNCTION = re.compile(r"^([A-Za-z_][A-Za-z0-9_]*)\(\) \{\s*$")
SOURCED = re.compile(r'^\s*\. "\$root/(tools/linux-userland/lib/[A-Za-z0-9_.-]+\.sh)"', re.M)


class PlanError(ValueError):
    pass


def read(rel, root=ROOT):
    with open(os.path.join(root, rel), encoding="utf-8") as f:
        return f.read()


def copyleft(expr):
    """True when the SPDX expression names a GPL or LGPL licence anywhere."""
    return any(COPYLEFT.match(t) for t in TOKEN.findall(expr) if t not in ("AND", "OR", "WITH"))


def parts(beside):
    """The copyleft parts of beside.json the image carries."""
    return [p for p in beside["parts"] if p.get("kind") in SHIPPED and copyleft(p.get("licence", ""))]


def pin_of(part):
    """The sources.txt name of a part: the directory of its source record,
    or its own name."""
    src = part.get("source") or ""
    if src.endswith("/SOURCE"):
        return os.path.basename(os.path.dirname(src))
    return part["name"]


def sources(text):
    """{name: (url, sha256)} of sources.txt."""
    out = {}
    for line in text.splitlines():
        f = line.split()
        if len(f) >= 3 and not line.startswith("#"):
            out[f[0]] = (f[1], f[2])
    return out


def strings(expr, lets):
    """The pin names a nix list expression gives: quoted lists joined by ++,
    a name bound earlier in the file, or map over a list of numbers."""
    out = []
    for term in expr.split("++"):
        term = term.strip()
        m = MAPPED.fullmatch(term)
        if m:
            prefix, nums = m.groups()
            out += [prefix + n for n in nums.split()]
            continue
        m = LIST.fullmatch(term)
        if m:
            out += re.findall(r'"([^"]*)"', m.group(1))
            continue
        if term in lets:
            out += lets[term]
            continue
        raise PlanError("userland.nix: cannot read the pins " + repr(term))
    return out


def recipes(nix):
    """{recipe: {"pins": [...], "files": [...]}} of the recipes block of
    userland.nix. A recipe made by a function (a crates.io program) is
    read as having no pins of its own here; no copyleft part is one."""
    lets = {}
    for m in re.finditer(r"^  ([A-Za-z]\w*) = ([^;\n]*);", nix, re.M):
        try:
            lets[m.group(1)] = strings(m.group(2), lets)
        except PlanError:
            pass
    start = nix.find("\n  recipes = {")
    if start < 0:
        raise PlanError("userland.nix: no recipes block")
    body, depth = [], 0
    for line in nix[start:].splitlines()[1:]:
        if depth == 0 and line.strip() == "};":
            break
        body.append(line)
        depth += line.count("{") - line.count("}")
    out = {}
    cur = None
    for line in body:
        m = re.match(r"^    ([A-Za-z0-9]+)\.pins = (.*);\s*$", line)
        if m:
            out[m.group(1)] = {"pins": strings(m.group(2), lets), "files": []}
            cur = None
            continue
        m = re.match(r"^    ([A-Za-z0-9]+) = \{\s*$", line)
        if m:
            cur = m.group(1)
            out[cur] = {"pins": [], "files": []}
            continue
        m = re.match(r"^    ([A-Za-z0-9]+) = ", line)
        if m:
            out[m.group(1)] = {"pins": [], "files": []}
            cur = None
            continue
        m = re.match(r"^      (pins|files) = (.*);\s*$", line)
        if m and cur:
            out[cur][m.group(1)] = strings(m.group(2), lets)
    return out


def outputs(text):
    """{output file: recipe} of licences.txt."""
    out = {}
    for line in text.splitlines():
        f = line.split()
        if len(f) >= 2 and not line.startswith("#"):
            out[os.path.basename(f[1])] = f[0]
    return out


def functions(text):
    """(the text outside shell functions, {function: its body})."""
    outside, bodies, cur = [], {}, None
    for line in text.splitlines():
        if line.lstrip().startswith("#"):
            continue
        m = FUNCTION.match(line)
        if m and cur is None:
            cur = m.group(1)
            bodies[cur] = []
        elif cur is not None and line == "}":
            cur = None
        elif cur is not None:
            bodies[cur].append(line)
        else:
            outside.append(line)
    return "\n".join(outside), {k: "\n".join(v) for k, v in bodies.items()}


def fetched(recipe, root=ROOT):
    """(the literal pins a recipe fetches, itself or through a function of a
    library it sources and calls, the library files)."""
    seen, libs, todo = set(), [], [os.path.join(RECIPES, recipe + ".sh")]
    bodies, texts = {}, []
    while todo:
        rel = todo.pop()
        outside, fns = functions(read(rel, root))
        texts.append(outside)
        bodies.update(fns)
        for lib in SOURCED.findall(outside):
            if lib not in libs:
                libs.append(lib)
                todo.append(lib)
    called, grew = set(), True
    while grew:
        grew = False
        reach = "\n".join(texts + [bodies[f] for f in called])
        for name in bodies:
            if name not in called and re.search(r"(^|[\s;&|(])%s\b" % re.escape(name), reach, re.M):
                called.add(name)
                grew = True
    for t in texts + [bodies[f] for f in called]:
        seen.update(FETCH.findall(t))
    return seen, libs


def plan(root=ROOT):
    """The parts, recipes and sources to gather, or PlanError naming every
    problem at once."""
    beside = json.loads(read(BESIDE, root))
    pinned = sources(read(SOURCES, root))
    recs = recipes(read(USERLAND_NIX, root))
    outs = outputs(read(LICENCES, root))
    problems, out_parts, used = [], [], {}
    for p in parts(beside):
        ships = (p.get("ships") or "").split()
        if not ships:
            problems.append(p["name"] + ": a copyleft part that names no program it ships in")
        reach = []
        for path in ships:
            prog = os.path.basename(path)
            rec = prog if prog in recs else outs.get(prog)
            if rec not in recs:
                problems.append("%s: no recipe builds %s" % (p["name"], path))
                continue
            if pin_of(p) not in recs[rec]["pins"]:
                problems.append("%s: recipe %s does not pin %s" % (p["name"], rec, pin_of(p)))
            reach.append(rec)
            used[rec] = recs[rec]
        out_parts.append({"name": p["name"], "licence": p["licence"], "ships": ships, "recipes": sorted(set(reach))})
    files = list(DRIVER)
    names = []
    for rec in sorted(used):
        script = os.path.join(RECIPES, rec + ".sh")
        if not os.path.isfile(os.path.join(root, script)):
            problems.append("recipe %s: no %s" % (rec, script))
            continue
        lit, libs = fetched(rec, root)
        for name in sorted(lit - set(used[rec]["pins"])):
            problems.append("recipe %s: fetches %s, which its pins in userland.nix do not name" % (rec, name))
        for rel in [script] + libs + used[rec]["files"]:
            if rel not in files:
                files.append(rel)
        for name in used[rec]["pins"]:
            if name not in names:
                names.append(name)
    srcs = []
    for name in names:
        if name not in pinned:
            problems.append("pin %s: not in %s" % (name, SOURCES))
            continue
        url, sha = pinned[name]
        srcs.append({"name": name, "url": url, "sha256": sha, "file": "sources/" + os.path.basename(url)})
    for rel in files:
        if not os.path.exists(os.path.join(root, rel)):
            problems.append("build file %s: not in the tree" % rel)
    taken = {}
    for s in srcs:
        if s["file"] in taken:
            problems.append("pins %s and %s: one file name" % (taken[s["file"]], s["name"]))
        taken[s["file"]] = s["name"]
    if problems:
        raise PlanError("\n".join(problems))
    return {
        "parts": out_parts,
        "recipes": {r: used[r]["pins"] for r in sorted(used)},
        "sources": srcs,
        "build": sorted(files),
    }


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def walk(rel, root):
    """Every file under rel, as paths relative to root."""
    top = os.path.join(root, rel)
    if os.path.isfile(top):
        return [rel]
    out = []
    for d, dirs, names in os.walk(top):
        dirs.sort()
        for n in sorted(names):
            out.append(os.path.relpath(os.path.join(d, n), root))
    return out


def build_files(p, root=ROOT):
    out = []
    for rel in p["build"]:
        out += walk(rel, root)
    return sorted(out)


def fetch(src, cache):
    """The cached file of a pin, downloaded when absent as
    tools/nonos-linux-userland-build does, and refused unless its bytes are
    the pinned ones."""
    path = os.path.join(cache, os.path.basename(src["url"]))
    if not os.path.isfile(path):
        os.makedirs(cache, exist_ok=True)
        part = "%s.part.%d" % (path, os.getpid())
        urls = [src["url"]]
        gnu = "https://ftp.gnu.org/gnu/"
        if src["url"].startswith(gnu):
            urls.append("https://mirrors.kernel.org/gnu/" + src["url"][len(gnu):])
        for url in urls:
            got = subprocess.call(["curl", "-fsSL", "--retry", "3", "--connect-timeout", "30",
                                   "--max-time", "600", "-o", part, url])
            if got == 0:
                os.replace(part, path)
                break
        else:
            if os.path.exists(part):
                os.remove(part)
            raise PlanError("%s: could not be fetched" % src["name"])
    got = sha256(path)
    if got != src["sha256"]:
        raise PlanError("%s: %s is %s, not the pinned %s" % (src["name"], path, got, src["sha256"]))
    return path


def manifest_bytes(p):
    return (json.dumps({k: p[k] for k in ("parts", "recipes", "sources")}, indent=1, sort_keys=True) + "\n").encode()


def gather(out, cache, root=ROOT):
    p = plan(root)
    if os.path.exists(out) and os.listdir(out):
        raise PlanError("%s: not empty" % out)
    for s in p["sources"]:
        dest = os.path.join(out, s["file"])
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        shutil.copyfile(fetch(s, cache), dest)
    for rel in build_files(p, root):
        dest = os.path.join(out, "build", rel)
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        shutil.copyfile(os.path.join(root, rel), dest)
        shutil.copymode(os.path.join(root, rel), dest)
    with open(os.path.join(out, "manifest.json"), "wb") as f:
        f.write(manifest_bytes(p))
    sums = sorted(walk("sources", out) + walk("build", out) + ["manifest.json"])
    with open(os.path.join(out, "SHA256SUMS"), "w", encoding="utf-8") as f:
        for rel in sums:
            f.write("%s  %s\n" % (sha256(os.path.join(out, rel)), rel))
    return p


def verify(out, root=ROOT):
    """The problems of a gathered directory against the tree: [] when every
    pinned source and build script is there with the right bytes, the
    manifest is the tree's, SHA256SUMS holds for every file and the
    directory holds nothing else."""
    p = plan(root)
    problems = []
    want = {}
    for s in p["sources"]:
        want[s["file"]] = s["sha256"]
    for rel in build_files(p, root):
        want["build/" + rel] = sha256(os.path.join(root, rel))
    want["manifest.json"] = hashlib.sha256(manifest_bytes(p)).hexdigest()
    have = set(walk(".", out)) if os.path.isdir(out) else set()
    have = {os.path.normpath(h) for h in have}
    sums = {}
    if "SHA256SUMS" in have:
        for line in read("SHA256SUMS", out).splitlines():
            f = line.split("  ", 1)
            if len(f) == 2:
                sums[f[1]] = f[0]
        have.discard("SHA256SUMS")
    else:
        problems.append("SHA256SUMS: missing")
    for rel in sorted(want):
        if rel not in have:
            problems.append("%s: missing" % rel)
            continue
        got = sha256(os.path.join(out, rel))
        if got != want[rel]:
            problems.append("%s: is %s, not %s" % (rel, got, want[rel]))
        if sums and sums.get(rel) != got:
            problems.append("%s: SHA256SUMS does not hold it" % rel)
    for rel in sorted(have - set(want)):
        problems.append("%s: not part of the set" % rel)
    for rel in sorted(set(sums) - set(want)):
        problems.append("SHA256SUMS: names %s, not part of the set" % rel)
    return problems


def describe(p):
    lines = []
    for part in p["parts"]:
        lines.append("%s (%s): %s" % (part["name"], part["licence"], " ".join(part["recipes"])))
    for rec, pins in p["recipes"].items():
        lines.append("recipe %s: %s" % (rec, " ".join(pins)))
    lines.append("%d sources, %d build paths" % (len(p["sources"]), len(p["build"])))
    return "\n".join(lines)


def main(argv=None, root=ROOT):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("out", nargs="?", help="an empty or missing directory to write")
    ap.add_argument("--plan", action="store_true", help="read the tree and fetch nothing")
    ap.add_argument("--verify", metavar="DIR", help="check a directory already written")
    ap.add_argument("--cache", default=os.environ.get("NONOS_SRC_CACHE") or os.path.join(ROOT, "target", "src-cache"))
    a = ap.parse_args(argv)
    try:
        if a.plan:
            print(describe(plan(root)))
            return 0
        if a.verify:
            problems = verify(os.path.abspath(a.verify), root)
        elif a.out:
            out = os.path.abspath(a.out)
            p = gather(out, os.path.abspath(a.cache), root)
            problems = verify(out, root)
            if not problems:
                print(describe(p))
                print("written to " + out)
        else:
            ap.error("give OUT, --plan or --verify DIR")
    except PlanError as e:
        print("copyleft sources: " + str(e).replace("\n", "\ncopyleft sources: "), file=sys.stderr)
        return 1
    for line in problems:
        print("copyleft sources: " + line, file=sys.stderr)
    if not problems and a.verify:
        print("copyleft sources: the set is complete")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
