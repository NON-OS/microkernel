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
"""The kernel profiles that ship, and the cargo features each is built with.

The standard kernel is what `tools/nix/config.nix` resolves for the
standard profile with its defaults (`smp`, `install`, not `dev`): the
profile's features, `nonos-smp`, `nonos-release`, with its drop list taken
out the way `without` there takes it out, so a feature that would bring a
dropped one in is replaced by its members. The resolver is repeated here
rather than run, because evaluating the flake needs its inputs fetched;
`features_of` refuses a resolve that no longer fits `Cargo.toml`."""

import tomllib

CORE_X86 = ("x86_64-core", "x86_64-nonos.json", ["microkernel-core"], [])
STANDARD = ("x86_64-standard", "x86_64-nonos.json",
            ["microkernel-full-gui", "nonos-server", "nonos-smp", "nonos-release"],
            ["capsule-serial-debug", "nonos-capsule-proof-io", "nonos-shared-group-posture"])
CORE_ARM = ("aarch64-core", "aarch64-nonos.json",
            ["microkernel-core", "nonos-arch-preview"], [])
PROFILES = (CORE_X86, STANDARD, CORE_ARM)


def table(root):
    with open(root / "Cargo.toml", "rb") as f:
        return tomllib.load(f)["features"]


def closure(features, fs):
    out = []
    stack = list(reversed(fs))
    while stack:
        f = stack.pop()
        if f in out or f not in features:
            continue
        out.append(f)
        stack.extend(reversed(features[f]))
    return out


def without(features, drop, fs):
    out = []
    for f in fs:
        if f in drop:
            continue
        if any(d in closure(features, [f]) for d in drop):
            out.extend(without(features, drop, features[f]))
        else:
            out.append(f)
    return out


def features_of(features, profile):
    """The features of a profile over a feature table, in order, each once.
    Refuses a feature the table does not have and a resolve that still
    turns a dropped feature on, so a profile that drifts from Cargo.toml is
    never measured as if it shipped."""
    name, _, listed, drop = profile
    unknown = [f for f in listed if f not in features]
    if unknown:
        raise SystemExit(f"{name}: Cargo.toml has no feature {', '.join(unknown)}")
    seen = []
    for f in without(features, drop, listed):
        if f not in seen:
            seen.append(f)
    kept = [d for d in drop if d in closure(features, seen)]
    if kept:
        raise SystemExit(f"{name}: still turns on {', '.join(kept)}")
    return seen


def resolve(root, profile):
    """(name, target JSON, comma-separated features) for one profile."""
    return profile[0], profile[1], ",".join(features_of(table(root), profile))


def named(name):
    for p in PROFILES:
        if p[0] == name:
            return p
    raise KeyError(f"no profile {name!r}; one of {', '.join(p[0] for p in PROFILES)}")
