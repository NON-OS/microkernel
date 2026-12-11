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

"""The tests of the Go standard library in a development image.

nonos.toml [store] go_tests = "K/N" puts batch K of the N batches the test
binaries make (the flake go-std-tests, packed by userland/nonos_go/gotests.py
so each fits what one store can carry) in the image for the go_tests capsule
to run. Each test binary is a program of its own, signed under go_tests'
identity, with go_tests' endpoints and
capabilities, and enrolled with the set: the store carries it at
/capsules/go_tests/<name> with its certificate, manifest and trailer, and the
the directory of the package at /go_tests/<name>.zip; /go_tests/index lists the batch,
and /go_tests/zoneinfo.zip is the time zone database the tests load.

Every test binary and the runner share go_tests' certificate and namespace,
each with its own manifest and so its own capsule id: revoking the
certificate revokes them all, and any data a service keys by namespace
rather than by capsule id is shared between them. A test binary runs in one
of go_tests' instance endpoint pairs; the kernel gives each spawn the first
pair no live program holds, so the pair of the runner is never handed out.

Only a development seal takes it: a release refuses the setting."""

import importlib.util
import json
import os
import sys

from . import capsules
from .run import say

SLUG = "go-tests"
FEATURE = "nonos-capsule-go-tests"


def _gotests():
    spec = importlib.util.spec_from_file_location("gotests", "userland/nonos_go/gotests.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def prepare(step, cfg, out, nix_build):
    """Signs nothing yet: names the batch test binaries as variants of
    go_tests for the capsule seal, and answers the store entries that carry
    them. No setting, no entries."""
    spec = cfg["store"].get("go_tests", "")
    if not spec:
        return []
    if cfg["release"] or not capsules.DEVELOPMENT:
        sys.exit("  nonos.toml: [store] go_tests is for development images only")
    if FEATURE not in cfg["enabled"]:
        sys.exit(f"  nonos.toml: [store] go_tests needs the {FEATURE} feature, whose capsule runs the tests")
    gotests = _gotests()
    k, n = gotests.parse_batch(spec)
    tests = nix_build(step, "go-std-tests")
    with open(os.path.join(tests, "index.json")) as f:
        index = json.load(f)
    all_batches = gotests.batches(index)
    if n != len(all_batches):
        sys.exit(f"  nonos.toml: [store] go_tests = \"{spec}\": the tests make {len(all_batches)} batches, "
                 f"each one image's store can carry")
    batch = all_batches[k - 1]
    work = os.path.join(out, "go_tests")
    os.makedirs(work, exist_ok=True)
    entry = {e["slug"]: e for e in capsules.catalogue()}.get(SLUG)
    if entry is None:
        sys.exit(f"  no {SLUG} capsule in the catalogue")
    listing = os.path.join(work, "index")
    with open(listing, "w") as f:
        for e in batch:
            f.write(f"{e['path']} {e['name']}\n")
    entries = ["--entry", f"/go_tests/index={listing}",
               "--entry", f"/go_tests/zoneinfo.zip={os.path.join(tests, 'zoneinfo.zip')}"]
    for e in batch:
        elf = os.path.join(tests, "bin", e["name"] + ".test")
        v = capsules.Variant(SLUG, elf, os.path.join(work, e["name"] + ".manifest.bin"),
                             os.path.join(work, e["name"] + ".zk_trailer.bin"))
        capsules.VARIANTS.append(v)
        base = f"/capsules/go_tests/{e['name']}"
        entries += ["--entry", f"{base}.elf={elf}",
                    "--entry", f"{base}.nonos_id_cert.bin={entry['cert']}",
                    "--entry", f"{base}.manifest.bin={v.manifest}",
                    "--entry", f"{base}.zk_trailer.bin={v.trailer}",
                    "--entry", f"/go_tests/{e['name']}.zip={os.path.join(tests, 'zip', e['name'] + '.zip')}"]
    size = sum(e["bin_bytes"] + e["zip_bytes"] for e in batch) + os.path.getsize(os.path.join(tests, "zoneinfo.zip"))
    say(f"  go_tests batch {k}/{n}: {len(batch)} packages, {size >> 20} MiB")
    return entries
