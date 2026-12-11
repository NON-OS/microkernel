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
"""The signer of the build host, nonos-sign, whose ML-DSA-65 signatures are
deterministic (docs/security/signing-determinism.md), is linked into nothing
that runs on a NONOS machine: not the kernel, not the loader, not any
capsule. On-device signers keep their own hedged draws. This walks the
path-dependency closure of the kernel crate, the loader and every capsule
(each Capsule.mk CAPSULE_DIR) and fails, naming the chain, when nonos-sign
is in one.

    python3 scripts/check_sign_host_only.py [--self-test]
"""

import argparse
import re
import sys
import tempfile
import tomllib
from pathlib import Path

SIGNER = "nonos-sign"


def deps(crate):
    """Directories of `crate` path dependencies, in every table."""
    try:
        doc = tomllib.loads((crate / "Cargo.toml").read_text())
    except (OSError, tomllib.TOMLDecodeError):
        return []
    tables = [doc.get(k, {}) for k in ("dependencies", "build-dependencies")]
    for t in doc.get("target", {}).values():
        tables += [t.get(k, {}) for k in ("dependencies", "build-dependencies")]
    return [(crate / s["path"]).resolve() for t in tables for s in t.values()
            if isinstance(s, dict) and "path" in s]


def chain(root, start, signer):
    """The path from `start` to `signer` through path dependencies, or None.
    Dev-dependencies are left out: a test of a capsule runs on the host."""
    seen, todo = {start: None}, [start]
    while todo:
        d = todo.pop()
        if d == signer:
            out = []
            while d is not None:
                out.append(str(d.relative_to(root)))
                d = seen[d]
            return list(reversed(out))
        for n in deps(d):
            if n not in seen:
                seen[n] = d
                todo.append(n)
    return None


def device_crates(root):
    """The kernel, the loader and the crate of every capsule."""
    out = [root, root / "nonos-bootloader"]
    for mk in sorted(root.glob("userland/*/Capsule.mk")):
        m = re.search(r"^CAPSULE_DIR\s*:?=\s*(\S+)", mk.read_text(), re.M)
        if m:
            out.append(root / m.group(1))
    return [c.resolve() for c in out if (c / "Cargo.toml").exists()]


def check(root):
    root = root.resolve()
    found = [c for c in (chain(root, d, root / SIGNER) for d in device_crates(root)) if c]
    for c in found:
        print(f"check_sign_host_only: {' -> '.join(c)}")
    return found


def self_test():
    with tempfile.TemporaryDirectory() as t:
        root = Path(t)
        for name, dep in (("nonos-sign", None), ("userland/lib", "../../nonos-sign"),
                          ("userland/capsule_a", "../lib"), ("userland/capsule_b", None)):
            (root / name).mkdir(parents=True)
            body = f'[package]\nname = "{Path(name).name}"\n'
            if dep:
                body += f'[dependencies]\nx = {{ path = "{dep}" }}\n'
            elif name == "userland/capsule_b":
                body += f'[dev-dependencies]\ns = {{ path = "../../nonos-sign" }}\n'
            (root / name / "Cargo.toml").write_text(body)
        for cap in ("a", "b"):
            (root / f"userland/capsule_{cap}/Capsule.mk").write_text(
                f"CAPSULE_DIR := userland/capsule_{cap}\n")
        found = check(root)
        assert found == [["userland/capsule_a", "userland/lib", "nonos-sign"]], found
    print("check_sign_host_only: self-test passed")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--self-test", action="store_true")
    if ap.parse_args().self_test:
        self_test()
        return 0
    root = Path(__file__).resolve().parent.parent
    if check(root):
        print("check_sign_host_only: FAIL, the host signer is linked into device code")
        return 1
    print(f"check_sign_host_only: nonos-sign is in none of {len(device_crates(root))} device crates")
    return 0


if __name__ == "__main__":
    sys.exit(main())
