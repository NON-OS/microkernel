#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""A variable a build script refuses to build without must be set for
every capsule that runs that script, in make and in the flake alike.

    python3 nonos-ci/build_env.py [--root DIR]

A build script refuses without V when it, or a module it mounts by mod or
#[path], holds env!("V"), env::var("V") or env::var_os("V") unwrapped or
expected, or a message "V is not set" beside a read of V. A script whose
main returns early unless a feature is on (CARGO_FEATURE_X ... return)
refuses only for a crate built with that feature.

The capsules are those make builds (each Capsule.mk with no prebuilt
program) and those the flake compiles (tools/nix/capsules.json). Each
runs its own build script and those of the path dependencies it reaches,
with the features cargo would turn on. make sets V for a capsule by
`export V` or by `$(<slug>_BIN): export V :=` in a .mk file; the flake by
`export V=` in the recipe of tools/nix/capsules.nix, for every capsule or
under lib.optionalString (e.slug == "<slug>" || ...).
"""

import argparse
import json
import os
import re
import sys
import tomllib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import src_closure  # noqa: E402

CARGO_SET = re.compile(r"^(CARGO\w*|OUT_DIR|TARGET|HOST|PROFILE|OPT_LEVEL|DEBUG|NUM_JOBS|RUSTC\w*|RUSTDOC\w*)$")
ENV_MACRO = re.compile(r'\benv!\(\s*"([A-Z][A-Z0-9_]*)"')
ENV_UNWRAP = re.compile(r'env::var(?:_os)?\(\s*"([A-Z][A-Z0-9_]*)"\s*\)\s*\.\s*(?:expect|unwrap)\s*\(')
ENV_READ = re.compile(r'env::var(?:_os)?\(\s*"([A-Z][A-Z0-9_]*)"\s*\)')
NOT_SET = re.compile(r'"([A-Z][A-Z0-9_]*) is not set')
FEATURE_GATE = re.compile(r'"CARGO_FEATURE_([A-Z0-9_]+)"\s*\)\s*\.\s*is_none\(\)\s*\{\s*return\s*;')
RUSTC_ENV = re.compile(r'cargo:rustc-env=([A-Z][A-Z0-9_]*)=')
MOD_DECL = re.compile(r'(#\[path\s*=\s*"([^"]+)"\]\s*)?(?:pub(?:\([^)]*\))?\s+)?mod\s+([a-z_][a-z0-9_]*)\s*;')


def build_files(tree, script):
    """The build script and the module files it mounts."""
    seen, todo = [], [script]
    while todo:
        f = todo.pop()
        if f in seen or f not in tree.files:
            continue
        seen.append(f)
        here = os.path.dirname(f)
        stem = os.path.splitext(os.path.basename(f))[0]
        for _, path, name in MOD_DECL.findall(tree.read(f)):
            if path:
                todo.append(src_closure.norm(os.path.join(here, path)))
                continue
            base = here if stem in ("mod", "build", "main", "lib") else os.path.join(here, stem)
            for cand in (os.path.join(base, name + ".rs"), os.path.join(base, name, "mod.rs")):
                todo.append(src_closure.norm(cand))
    return seen


def refusals(tree, script):
    """(variables the script refuses to build without, feature it needs on
    for that, or None)."""
    files = build_files(tree, script)
    text = "\n".join(tree.read(f) for f in files)
    main = tree.read(script)
    emitted = set(RUSTC_ENV.findall(text))
    read = set(ENV_READ.findall(text))
    need = set(ENV_MACRO.findall(text)) | set(ENV_UNWRAP.findall(text))
    need |= {v for v in NOT_SET.findall(text) if v in read}
    need = {v for v in need if not CARGO_SET.match(v) and v not in emitted}
    gate = FEATURE_GATE.search(main)
    return need, (gate.group(1).lower().replace("_", "-") if gate else None)


def same_feature(a, b):
    return a.replace("_", "-").lower() == b.replace("_", "-").lower()


class Crate:
    def __init__(self, tree, d):
        self.dir = d
        m = tomllib.loads(tree.read(os.path.join(d, "Cargo.toml")))
        pkg = m.get("package", {})
        build = pkg.get("build")
        if build is False:
            self.script = None
        elif isinstance(build, str):
            self.script = src_closure.norm(os.path.join(d, build))
        else:
            self.script = src_closure.norm(os.path.join(d, "build.rs")) if os.path.join(d, "build.rs") in tree.files else None
        self.features = m.get("features", {})
        self.deps = {}
        tables = [m.get("dependencies", {}), m.get("build-dependencies", {})]
        for t in m.get("target", {}).values():
            tables += [t.get("dependencies", {}), t.get("build-dependencies", {})]
        for t in tables:
            for name, spec in t.items():
                if isinstance(spec, dict) and "path" in spec:
                    self.deps[name] = {
                        "dir": src_closure.norm(os.path.join(d, spec["path"])),
                        "optional": spec.get("optional", False),
                        "default": spec.get("default-features", spec.get("default_features", True)),
                        "features": list(spec.get("features", [])),
                    }


def resolve(tree, root_dir, root_features, cache):
    """dir -> features on, for each crate a capsule's build reaches by path
    dependencies, as cargo unifies them."""
    on = {}
    active = {}
    todo = [(root_dir, set(root_features))]
    while todo:
        d, feats = todo.pop()
        if d not in cache:
            if os.path.join(d, "Cargo.toml") not in tree.files:
                continue
            cache[d] = Crate(tree, d)
        c = cache[d]
        have = on.setdefault(d, set())
        acts = active.setdefault(d, set())
        new = set(feats) - have
        if not new and d in on and acts:
            continue
        have |= new
        # expand features to more features, optional deps and dep features
        expanded, stack, dep_feats = set(), list(have), {}
        while stack:
            f = stack.pop()
            if f in expanded:
                continue
            expanded.add(f)
            for item in c.features.get(f, []):
                if item.startswith("dep:"):
                    acts.add(item[4:])
                elif "/" in item:
                    dep, df = item.split("/", 1)
                    weak = dep.endswith("?")
                    dep = dep.rstrip("?")
                    if not weak:
                        acts.add(dep)
                    dep_feats.setdefault(dep, set()).add(df)
                elif item in c.features:
                    stack.append(item)
                elif item in c.deps:
                    acts.add(item)
        have |= expanded
        for name, dep in c.deps.items():
            if dep["optional"] and name not in acts:
                continue
            feats = set(dep["features"]) | dep_feats.get(name, set())
            if dep["default"]:
                feats.add("default")
            prev = on.get(dep["dir"], set())
            if not feats <= prev or dep["dir"] not in on:
                todo.append((dep["dir"], feats))
    return on


def make_capsules(tree):
    out = {}
    for f in sorted(tree.files):
        if not f.endswith("/Capsule.mk"):
            continue
        text = tree.read(f)
        vals = dict(re.findall(r"^(CAPSULE_[A-Z_]+)\s*:?=\s*(.*?)\s*$", text, re.M))
        slug, d = vals.get("CAPSULE_SLUG"), vals.get("CAPSULE_DIR", os.path.dirname(f))
        if not slug or vals.get("CAPSULE_PREBUILT_BIN"):
            continue
        feats = re.split(r"[\s,]+", vals.get("CAPSULE_CARGO_FEATURES", "").strip())
        out[slug] = (d, {x for x in feats if x})
    return out


def flake_capsules(tree):
    cat = json.loads(tree.read(os.path.join("tools", "nix", "capsules.json")))
    out = {}
    for e in cat:
        if e.get("prebuilt"):
            continue
        feats = re.split(r"[\s,]+", e.get("cargo_features", "").strip())
        out[e["slug"]] = (e["dir"], {x for x in feats if x})
    return out


def make_sets(tree):
    """(variables make exports for every build, slug -> variables it
    exports for that capsule's program)."""
    every, per = set(), {}
    for f in sorted(tree.files):
        if not (f.endswith(".mk") or os.path.basename(f) == "Makefile"):
            continue
        if f.startswith(("userland/upstream-src/", "third_party/")):
            continue
        for line in tree.read(f).splitlines():
            m = re.match(r"^export\s+([A-Z_][A-Z0-9_ \t]*?)\s*(?:[:?+]?=.*)?$", line)
            if m:
                every |= set(m.group(1).split())
                continue
            m = re.match(r"^(.*?):\s*export\s+([A-Z_][A-Z0-9_]*)\s*[:?+]?=", line)
            if m:
                for slug in re.findall(r"\$\(([A-Za-z0-9_-]+)_BIN\)", m.group(1)):
                    per.setdefault(slug, set()).add(m.group(2))
    return every, per


def flake_sets(tree):
    """(variables the flake's capsule recipe sets for every capsule, slug
    -> variables it sets only for that capsule)."""
    nix = os.path.join("tools", "nix", "capsules.nix")
    text = tree.read(nix)
    code, bodies = src_closure.lex(text)
    start = text.find("compiled =")
    end = text.find("\n  one =", start)
    every, per = set(), {}
    for m in re.finditer(r"\bexport\s+([A-Z_][A-Z0-9_]*)=", text):
        if not start <= m.start() < end:
            continue
        inner = [(a, b) for a, b in bodies if a <= m.start() < b]
        if not inner:
            continue
        a, _ = max(inner)
        cond = re.search(r"lib\.optionalString\s*\(([^()]*)\)\s*''$", text[max(0, a - 300):a])
        if cond is None:
            every.add(m.group(1))
            continue
        slugs = re.findall(r'e\.slug\s*==\s*"([^"]+)"', cond.group(1))
        if not slugs or re.sub(r'e\.slug\s*==\s*"[^"]+"|\|\||\s', "", cond.group(1)):
            continue
        for s in slugs:
            per.setdefault(s, set()).add(m.group(1))
    return every, per


def check(root, overrides=None):
    tree = src_closure.Tree(root, overrides)
    cache, scripts = {}, {}
    problems = []
    sides = [
        ("make", make_capsules(tree), make_sets(tree), "a .mk file"),
        ("the flake", flake_capsules(tree), flake_sets(tree), "tools/nix/capsules.nix"),
    ]
    count = 0
    for side, capsules, (every, per), where in sides:
        for slug, (d, feats) in sorted(capsules.items()):
            if os.path.join(d, "Cargo.toml") not in tree.files:
                continue
            count += 1
            on = resolve(tree, d, feats | {"default"}, cache)
            for crate_dir, crate_feats in sorted(on.items()):
                c = cache.get(crate_dir)
                if c is None or c.script is None:
                    continue
                if c.script not in scripts:
                    scripts[c.script] = refusals(tree, c.script)
                need, gate = scripts[c.script]
                if gate and not any(same_feature(gate, f) for f in crate_feats):
                    continue
                for v in sorted(need - every - per.get(slug, set())):
                    problems.append(
                        f"capsule {slug} ({d}) runs {c.script}, which refuses to build without {v}; "
                        f"{side} does not set it for {slug} ({where})")
    return count, problems


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--root", default=os.path.abspath(os.path.join(os.path.dirname(__file__), "..")))
    a = ap.parse_args(argv)
    count, problems = check(a.root)
    for p in problems:
        print(f"build_env: {p}", file=sys.stderr)
    if problems:
        return 1
    print(f"build_env: the {count} capsule builds of make and the flake each set what their build scripts need")
    return 0


if __name__ == "__main__":
    sys.exit(main())
