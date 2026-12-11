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

"""Kernel and capsule features added to the copy alone, each behind its gate
in tools/nonos-dev-image."""

import json
import re
import sys
import tomllib

from . import paths, tree


def selftest_panic():
    """The capsule_linux of the selftest image is built with selftest-panic, so
    its boot shows the answer of the Terminal to a panic inside a box. Only
    here, in the capsules.json of the copy, for this profile: the next build of
    any other profile copies the file of the checkout back, and
    scripts/check_copy_only_features.py fails any committed build that names
    the feature."""
    path = paths.TREE / "tools/nix/capsules.json"
    path.write_text(json.dumps(panicking(json.loads(path.read_text())), indent=1) + "\n")
    tree.commit()


def panicking(entries):
    """The entries of capsules.json with selftest-panic added to the
    cargo_features of capsule_linux, keeping any it already has
    (scripts/selftest_panic_fixture.py)."""
    for e in entries:
        if e["slug"] == "linux":
            have = [f for f in e["cargo_features"].split(",") if f]
            e["cargo_features"] = ",".join(have + ["selftest-panic"] * ("selftest-panic" not in have))
    return entries


def with_features(text, names):
    """The text of nonos.toml with each of `names` on its features line, once,
    or None if it has no features line."""
    m = re.search(r"^features = \[(.*)\]$", text, flags=re.M)
    if not m:
        return None
    have = [f for f in m.group(1).split(", ") if f]
    have += [f'"{n}"' for n in names if f'"{n}"' not in have]
    return text[:m.start()] + "features = [" + ", ".join(have) + "]" + text[m.end():]


def add_features(names, what):
    """`names` added to the nonos.toml features of the copy, the copy only."""
    toml = paths.TREE / "nonos.toml"
    text = with_features(toml.read_text(), names)
    if text is None:
        sys.exit(f"nonos-dev-image: nonos.toml has no features line to add {what} to")
    toml.write_text(text)


def bringup_trace():
    """The bring-up trace image: the kernel
    built with nonos-bringup-trace and capsule_acpi with bringup-trace, both in
    the copy only; scripts/check_copy_only_features.py keeps the one of the
    capsule out of every committed build."""
    add_features(["nonos-bringup-trace"], "the trace")
    path = paths.TREE / "tools/nix/capsules.json"
    entries = json.loads(path.read_text())
    for e in entries:
        if e["slug"] == "acpi":
            have = [f for f in e["cargo_features"].split(",") if f]
            e["cargo_features"] = ",".join(have + ["bringup-trace"] * ("bringup-trace" not in have))
    path.write_text(json.dumps(entries, indent=1) + "\n")
    tree.commit()


def cargo_features():
    """The feature names of the kernel, from the Cargo.toml of the checkout."""
    with open(paths.ROOT / "Cargo.toml", "rb") as f:
        return set(tomllib.load(f).get("features", {}))


def unknown_features(names, known):
    """The names asked for that the kernel does not define, in order."""
    return [n for n in names if n not in known]


def extra_features(names):
    """Kernel features added to the nonos.toml of the copy, the copy only: a
    lane that needs a driver its profile leaves out, such as the NIC rows of
    the hardware matrix on the selftest image. A name the kernel does not
    define stops the build by name rather than reaching the seal."""
    unknown = unknown_features(names, cargo_features())
    if unknown:
        sys.exit(f"nonos-dev-image: no kernel feature {', '.join(unknown)} in Cargo.toml")
    add_features(names, "--with-feature")
    tree.commit()


def agentproof_job(job_dir):
    """The Terminal of the copy built headless, running the job in `job_dir`
    (tools/agentproof_gauntlet/image.py): a Gauntlet image, never a release."""
    from agentproof_gauntlet.image import place
    place(paths.TREE, job_dir)
    tree.commit()
