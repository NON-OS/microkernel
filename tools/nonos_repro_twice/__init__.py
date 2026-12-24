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
"""Two builds of what comes before signing, from two clean trees of one
commit, compared file by file (tools/nonos-repro-twice).

The trees are `git archive` copies built one after the other at one path,
with no cargo state kept between them, under different environments: the
first with SOURCE_DATE_EPOCH unset, the second with it set, each with its own
time zone, locale and umask; the kernel always takes the commit time, as
make and nix give it (kernel_env). What is built needs no key:
every capsule of tools/nix/capsules.json that cargo builds from source with
core or core and alloc. The kernel ELF is built too when NONOS_SIGNING_KEY
names a key, since a release kernel signs its manifest as it builds, or
unsigned when asked (UNSIGNED_RELEASE); the
bootloader embeds the public keys and the kernel attest root, so it is
built and compared after signing, on the machine that holds the keys."""

import hashlib
from pathlib import Path

# The environment of each build; everything else is what the caller has.
ENVS = (
    {"TZ": "UTC", "LC_ALL": "C", "SOURCE_DATE_EPOCH": None},
    {"TZ": "Pacific/Kiritimati", "LC_ALL": "C.UTF-8", "SOURCE_DATE_EPOCH": "commit"},
)
UMASKS = (0o022, 0o077)
CORE_STD = ("core", "core,alloc")

# The release profile of Cargo.toml, as overrides of the dev profile, and
# the release defaults it leaves out. build.rs signs the manifest when cargo
# names the profile release and refuses one with no key; under the dev name
# it writes a signature of 64 zero bytes, so this kernel is the release
# kernel but for those bytes of .nonos.sig. Dependencies take the release
# opt-level too, over the dev profile's own setting for them.
UNSIGNED_RELEASE = (
    "profile.dev.opt-level=3",
    'profile.dev.lto="fat"',
    "profile.dev.codegen-units=1",
    'profile.dev.panic="abort"',
    'profile.dev.strip="debuginfo"',
    "profile.dev.debug=false",
    "profile.dev.overflow-checks=true",
    "profile.dev.debug-assertions=false",
    "profile.dev.incremental=false",
    'profile.dev.package."*".opt-level=3',
)


def unsigned_args():
    """The cargo arguments that build the release kernel unsigned."""
    return [arg for c in UNSIGNED_RELEASE for arg in ("--config", c)]


def capsules(entries, only=()):
    """The capsules a keyless machine builds from source, in registry order:
    cargo-built with no std, not prebuilt, for the NONOS user target. `only`
    keeps the named slugs; a slug it names that is not buildable here is an
    error, so a typo is never a silent pass."""
    out = [e for e in entries
           if e.get("build_std") in CORE_STD and not e.get("prebuilt")
           and e.get("target") == "x86_64-nonos-user"]
    if only:
        known = {e["slug"] for e in out}
        missing = sorted(set(only) - known)
        if missing:
            raise ValueError(f"not a capsule built from source here: {', '.join(missing)}")
        out = [e for e in out if e["slug"] in only]
    return out


def env_for(index, commit_time, base):
    """The environment of build `index` (0 or 1) over `base`; a
    SOURCE_DATE_EPOCH of None is removed, "commit" is the commit's time."""
    env = dict(base)
    for k, v in ENVS[index].items():
        if v is None:
            env.pop(k, None)
        else:
            env[k] = str(commit_time) if v == "commit" else v
    return env


def kernel_env(env, commit_time, key):
    """The environment the kernel of a build is made in: that build's, with
    the key and the commit time as SOURCE_DATE_EPOCH, which make and nix
    always pass. The kernel embeds that time in its manifest, so a kernel
    built without it is not the kernel either makes."""
    kenv = dict(env, SOURCE_DATE_EPOCH=str(commit_time))
    kenv["NONOS_SIGNING_KEY"] = key
    return kenv


def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while block := f.read(1 << 20):
            h.update(block)
    return h.hexdigest()


def compare(first, second):
    """(identical names, differing names, names built only once) of two
    {name: sha256} maps, each sorted."""
    same = sorted(n for n in first if second.get(n) == first[n])
    differ = sorted(n for n in first if n in second and second[n] != first[n])
    once = sorted(set(first) ^ set(second))
    return same, differ, once


def verdict(first, second, unbuilt=()):
    """(exit status, lines to print): 0 and `REPRO: <n> files identical` when
    every file was built twice to the same bytes, else 1 and what was not.
    A capsule in `unbuilt` did not build from a bare tree, so it was never
    compared: it fails the run, named, though it is no difference."""
    same, differ, once = compare(first, second)
    lines = [f"differs: {n} {first[n][:16]} {second[n][:16]}" for n in differ]
    lines += [f"built once: {n}" for n in once]
    lines += [f"not built from a bare tree: {s}" for s in sorted(unbuilt)]
    if not first or differ or once:
        return 1, lines + [f"REPRO: {len(differ)} differ, {len(once)} built once, {len(same)} identical"]
    if unbuilt:
        return 1, lines + [f"REPRO: {len(same)} files identical, {len(unbuilt)} capsules not built"]
    return 0, lines + [f"REPRO: {len(same)} files identical"]


def outputs(root):
    """{name relative to root: sha256} of every file under root."""
    root = Path(root)
    return {str(p.relative_to(root)): sha(p) for p in sorted(root.rglob("*")) if p.is_file()}


# The capsules `--quick` builds: one of each kind, small enough that both
# builds take a couple of minutes. A program with no services, the file
# service every capsule reads through, a driver, and an app of the toolkit.
QUICK = ("hello", "vfs", "driver-virtio-rng", "calculator")
