#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""The certificate store is updated only through signed updates (O-N6). It is
nonos_tls compiled-in table (userland/nonos_tls/src/roots), so it changes
only with a build, and a release build is signed. This holds it there:

  - every file under roots/ matches nonos-ci/trust-store.sha256, so a
    changed store is a deliberate change in the same commit, never a side
    effect;
  - nothing under roots/ holds mutable state or reads anything at run time
    (static mut, a cell, a lock, an atomic, a file, an IPC call), and the
    only bytes it includes are its own store.bin, but for the development
    files (dev*.rs), which mod.rs compiles only under the devnet feature
    that no release carries (scripts/check_devnet_feature.py), and which
    include the throwaway root of only the local test chain (tools/devnet/tls);
  - no Cargo.toml in the tree depends on another root store (webpki-roots,
    rustls-native-certs, openssl-probe).

Usage: check-trust-store.py [root]      check the tree
       check-trust-store.py --selftest  also show a planted drift, a mutable
                                        root, a second store and a development
                                        root outside devnet caught
       check-trust-store.py --write     rewrite the pin from the tree
"""
import hashlib
import os
import re
import shutil
import sys
import tempfile

TOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROOTS = "userland/nonos_tls/src/roots"
PIN = "nonos-ci/trust-store.sha256"
MUTABLE = re.compile(r"static\s+mut\b|\b(Ref)?Cell\b|\bMutex\b|\bRwLock\b|\bAtomic\w+|\bOnceCell\b"
                     r"|\bmk_ipc_\w+|\bmk_vfs_\w+|\bstd::fs\b|\bopen\s*\(")
DEVNET_TLS = "../../../../tools/devnet/tls/"
INCLUDE = re.compile(r'include_bytes!\s*\(\s*"([^"]+)"')
OTHER_STORE = re.compile(r'^\s*"?(webpki-roots|rustls-native-certs|openssl-probe)"?\s*=', re.M)


def digests(root):
    base = os.path.join(root, ROOTS)
    return {f: hashlib.sha256(open(os.path.join(base, f), "rb").read()).hexdigest()
            for f in sorted(os.listdir(base))}


def pinned(root):
    lines = open(os.path.join(root, PIN)).read().split("\n")
    return dict((l.split("  ")[1], l.split("  ")[0]) for l in lines if l and not l.startswith("#"))


def check(root):
    out, now, want = [], digests(root), pinned(root)
    for f in sorted(set(now) | set(want)):
        if now.get(f) != want.get(f):
            out.append(f"{ROOTS}/{f}: the trust store changed without {PIN} saying so")
    for f in now:
        if not f.endswith(".rs"):
            continue
        text = open(os.path.join(root, ROOTS, f)).read()
        if MUTABLE.search(text):
            out.append(f"{ROOTS}/{f}: mutable or run-time state: {MUTABLE.search(text).group(0)}")
        for inc in INCLUDE.findall(text):
            dev = f.startswith("dev") and inc.startswith(DEVNET_TLS)
            if inc != "store.bin" and not dev:
                out.append(f"{ROOTS}/{f}: includes {inc}")
    gates = open(os.path.join(root, ROOTS, "mod.rs")).read()
    for f in (f for f in now if f.startswith("dev") and f.endswith(".rs")):
        decl = re.search(r'#\[cfg\(feature = "devnet"\)\]\s*(pub(\(crate\))? )?mod ' + f[:-3] + ";", gates)
        if not decl:
            out.append(f"{ROOTS}/mod.rs: {f[:-3]} is not compiled under devnet alone")
    for d, _, files in os.walk(root):
        if "/target" in d or "/.git" in d:
            continue
        if "Cargo.toml" in files:
            m = OTHER_STORE.search(open(os.path.join(d, "Cargo.toml")).read())
            if m:
                out.append(f"{os.path.relpath(d, root)}/Cargo.toml: a second root store, {m.group(1)}")
    return out


def selftest():
    for name, plant in (("drift", lambda r: open(os.path.join(r, ROOTS, "extra.rs"), "a").write("// x\n")),
                        ("mutable", lambda r: plant_rs(r, "static mut MORE: [[u8; 32]; 0] = [];\n")),
                        ("second", lambda r: plant_toml(r, 'webpki-roots = "0.26"\n')),
                        ("ungated", ungate)):
        with tempfile.TemporaryDirectory() as t:
            shutil.copytree(os.path.join(TOP, ROOTS), os.path.join(t, ROOTS))
            os.makedirs(os.path.join(t, "nonos-ci"))
            shutil.copy(os.path.join(TOP, PIN), os.path.join(t, PIN))
            if check(t):
                return f"selftest: the copied tree fails before {name} is planted"
            plant(t)
            if not check(t):
                return f"selftest: a planted {name} passes"
    return None


def plant_rs(root, line):
    path = os.path.join(root, ROOTS, "lookup.rs")
    open(path, "a").write(line)
    write_pin(root)


def ungate(root):
    path = os.path.join(root, ROOTS, "mod.rs")
    text = open(path).read().replace('#[cfg(feature = "devnet")]\npub(crate) mod dev;', "pub(crate) mod dev;")
    open(path, "w").write(text)
    write_pin(root)


def plant_toml(root, line):
    os.makedirs(os.path.join(root, "userland/x"))
    open(os.path.join(root, "userland/x/Cargo.toml"), "w").write("[dependencies]\n" + line)


def write_pin(root):
    body = "".join(f"{h}  {f}\n" for f, h in digests(root).items())
    open(os.path.join(root, PIN), "w").write(
        "# nonos_tls's compiled-in trust store (nonos-ci/check-trust-store.py)\n" + body)


def main(argv):
    if "--write" in argv:
        write_pin(TOP)
        return 0
    root = next((a for a in argv if not a.startswith("--")), TOP)
    if "--selftest" in argv:
        bad = selftest()
        if bad:
            print(bad)
            return 1
    failed = check(root)
    for f in failed:
        print(f"trust-store: {f}")
    if not failed:
        print(f"trust-store: {len(digests(root))} files pinned, nothing mutable, no second store")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
