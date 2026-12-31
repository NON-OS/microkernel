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
"""nonos-preflight [--profile P]... [--capsules DIR] [--skip-inputs]
[--write-profiles | --check-profiles]: the configuration checks for every
image, or the profiles named (P is a profile, or P-dev for its twin)."""

import argparse
import json
import subprocess
import sys
import tomllib
from pathlib import Path

from . import checks, lanes, profiles, store_groups

ROOT = Path(__file__).resolve().parent.parent.parent
# Capsules whose Capsule.mk changed since the last release seal: the exact
# (sealed, wanted) pair of (required, optional) caps each excuses, and why.
# The next seal of the release signer takes them in (docs/release/next-seal.md,
# release row REL-9). Said on every run; any other drift of the
# capsule, or an entry that no longer matches, fails.
PENDING = {
    "browser": ((0x183D, 0x100), (0x187D, 0x100), "FileSystem added"),
    "linux": ((0x104001979, 0x600000004), (0x104001979, 0x610000004), "Keyring added"),
    "nsh-attest": ((0x80000079, 0x100), (0x8000080000079, 0x100), "Enrol added"),
}


def sizer(root, catalogue, capsules):
    """The size of a store file where it can be found without a build."""
    built = {f"{e['dir']}/target/{e['target']}/release/{e['bin']}": f"{e['slug']}/{e['bin']}" for e in catalogue}

    def size_of(file):
        cands = [root / file]
        if capsules and file in built:
            cands.insert(0, capsules / built[file])
        if capsules and file.startswith("target/upstream-"):
            slug, rest = file[len("target/upstream-"):].split("/", 1)
            cands.insert(0, capsules / slug / rest)
        return next((p.stat().st_size for p in cands if p.is_file()), None)
    return size_of


def run(a):
    root = Path(a.root).resolve()
    if a.write_profiles or a.check_profiles:
        try:
            fresh = profiles.generate(root)
        except RuntimeError as e:
            return [f"profiles: {e}"]
        path = root / profiles.PROFILES
        if a.write_profiles:
            path.write_text(fresh)
        elif path.read_text() != fresh:
            return [f"profiles: {profiles.PROFILES} is not what config.nix resolves: run nonos-preflight --write-profiles"]
    sys.path.insert(0, str(root / "scripts"))
    import check_attest_probe_caps as attest  # noqa: E402
    import check_sealed_caps as sealed_caps  # noqa: E402
    read = lambda p: json.loads((root / p).read_text())
    catalogue, dev_rows = read("tools/nix/capsules.json"), read("tools/nix/capsules-dev.json")
    dev_rows = {r["slug"]: r.get("dev_optional_caps", "") for r in dev_rows}
    store_json = read("tools/nix/store.json")
    cargo = set(tomllib.loads((root / "Cargo.toml").read_text())["features"])
    images = dict(profiles.images(profiles.load(root)))
    wanted = a.profile or sorted(images)
    size_of = sizer(root, catalogue, Path(a.capsules).resolve() if a.capsules else None)
    manifest = lambda p: (root / p).read_bytes() if (root / p).is_file() else None
    out = [f"no image {w}: one of {', '.join(sorted(images))}" for w in wanted if w not in images]
    for label in (w for w in wanted if w in images):
        img = images[label]
        enabled, dev = set(img["enabled"]), not img["release"]
        caps = checks.shipped(catalogue, enabled)
        out += checks.store(label, store_groups.packed(img, enabled), store_json, size_of)
        out += checks.sealed(label, caps, dev_rows, dev, manifest, sealed_caps.caps, PENDING)
        out += checks.grants(label, caps, dev_rows, dev)
        out += checks.image_ceiling(label, caps, dev_rows, dev)
        out += checks.no_direct(label, caps, dev)
    out += lanes.lanes(images, cargo, catalogue, store_json)
    if attest.main([]) != 0:
        out.append("lane attest: a probe is refused before the attestation gate (scripts/check_attest_probe_caps.py)")
    if not a.skip_inputs:
        r = subprocess.run([sys.executable, "tools/nix/inputs.py", "--check"], cwd=root, capture_output=True, text=True)
        if r.returncode != 0:
            out.append("inputs: tools/nix/inputs.json is not current: python3 tools/nix/inputs.py")
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos-preflight", description=__doc__.split("\n\n")[0])
    ap.add_argument("--profile", action="append", default=[])
    ap.add_argument("--root", default=str(ROOT))
    ap.add_argument("--capsules", help="a built capsule set (nix build .#<profile>-dev.devCapsules), for the sizes of the store")
    ap.add_argument("--skip-inputs", action="store_true", help="leave out the inputs.json check")
    ap.add_argument("--write-profiles", action="store_true", help="write profiles.json from config.nix (nix eval)")
    ap.add_argument("--check-profiles", action="store_true", help="hold profiles.json to config.nix (nix eval)")
    failures = run(ap.parse_args(argv))
    for f in failures:
        print(f"preflight: {f}", file=sys.stderr)
    for slug, (sealed, wanted, why) in PENDING.items():
        print(f"preflight: note: {slug}'s release manifest awaits the next seal: sealed "
              f"{sealed[0]:#x}/{sealed[1]:#x}, Capsule.mk {wanted[0]:#x}/{wanted[1]:#x}: {why}")
    if not failures:
        print("preflight: every image's configuration passes")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
