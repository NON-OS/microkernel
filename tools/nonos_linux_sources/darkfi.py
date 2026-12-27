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

"""The four DarkFi contents, made and checked in one command on the machine
that builds them, and kept in the source cache the seal reads:

    tools/nonos-darkfi-contents [--work DIR] [--cache DIR] [--check]

It runs the builds docs/using/darkfi.md names, in order: a clone of
DarkFi at the pinned commit; darkfi-build.sh for drk, darkfid, minerd and
darkirc; darkfi-wallet-box.sh and darkirc-box.sh for the wallet's, the
local chain's and DarkIRC's contents; darkfi-app-root.sh, -mesa.sh,
-build.sh and -pack.sh for the app's. Each step leaves a stamp in
WORK/.done and is skipped once it has one, so a run cut short goes on where
it stopped. Last, each content is bundled as the seal bundles it and held
to its pin in linux-catalogue.sources.lock.json: one that holds goes into
NONOS_LINUX_SOURCES_CACHE, one that does not is named with what it gives
and what is pinned, and the run fails. It writes no pin.

Before any build it names, in one list, every tool, toolchain and right the
builds need that this machine lacks, and the disk free under WORK. --check
stops there. Each step prints its wall time and the disk WORK holds."""

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from . import cache
from .pins import ROOT, digest_of, pins

SOURCES = ROOT / "tools/nix/sources"
COMMIT = "2e2de47c699529600085649b69c5c1878164e79a"
REPO = "https://github.com/darkrenaissance/darkfi"
RUST = "1.97.0"
TARGETS = ("x86_64-unknown-linux-musl", "wasm32-unknown-unknown")
PROGRAMS = ("drk", "darkfid", "minerd", "darkirc")
TOOLS = ("git", "nix", "rustup", "curl", "sha256sum", "tar", "chroot", "mount", "b3sum")
# What the builds hold at their largest; the run refuses to start with less
# free. drk alone, built on a 4-core machine, took 685 s, 1.4 GiB of target
# and 625 MiB of cargo's registry beside a 167 MiB clone; the other three
# share that target, and the app adds Alpine's chroot and its mesa. Each
# run prints what WORK holds, so the build server's first run measures it.
DISK_GB = 30
CONTENT = {"darkfi-drk": "content/darkfi-drk", "darkfi-darkfid": "content/darkfi-darkfid",
           "darkfi-darkirc": "content/darkfi-darkirc", "darkfi-app": "app-out/darkfi-app.tar"}


def lacking(work: Path, which=shutil.which, run=subprocess.run, euid=os.geteuid, free=None) -> list:
    """Every tool, toolchain and right the builds need that is not here."""
    out = [f"{t}: not on PATH" for t in TOOLS if not which(t)]
    if which("rustup"):
        have = run(["rustup", "toolchain", "list"], capture_output=True, text=True).stdout
        if RUST not in have:
            out.append(f"rustup toolchain {RUST}: rustup toolchain install {RUST}")
        else:
            got = run(["rustup", "target", "list", "--installed", "--toolchain", RUST],
                      capture_output=True, text=True).stdout.split()
            out += [f"rust std {t} for {RUST}: rustup target add --toolchain {RUST} {t}" for t in TARGETS if t not in got]
    if euid() != 0:
        out.append("root: darkfi-app-root.sh's chroot and its bind mounts need it")
    room = free(work) if free else shutil.disk_usage(work if work.exists() else work.parent).free
    if room < DISK_GB << 30:
        out.append(f"disk: {room >> 30} GiB free under {work}, the builds hold up to {DISK_GB} GiB")
    return out


def steps(work: Path) -> list:
    """(stamp, command) in the order the builds run."""
    src, built = work / "src", work / "built"
    s = lambda name, *args: [str(SOURCES / name), *map(str, args)]  # noqa: E731
    out = [("clone", ["sh", "-c", f'[ -d "{src}/.git" ] || git clone --quiet {REPO} "{src}"; '
                                  f'git -C "{src}" checkout --quiet --detach {COMMIT}'])]
    out += [(f"build-{p}", s("darkfi-build.sh", src, p, built / p)) for p in PROGRAMS]
    out += [("wallet-box", s("darkfi-wallet-box.sh", src, built, work / CONTENT["darkfi-drk"],
                             work / CONTENT["darkfi-darkfid"])),
            ("darkirc-box", s("darkirc-box.sh", src, built / "darkirc", work / CONTENT["darkfi-darkirc"])),
            ("app-root", s("darkfi-app-root.sh", work / "app")),
            ("app-mesa", s("darkfi-app-mesa.sh", work / "app")),
            ("app-build", s("darkfi-app-build.sh", src, work / "app")),
            ("app-pack", s("darkfi-app-pack.sh", src, work / "app", work / "app-out"))]
    return out


def held(work: Path, kept: Path, pinned: dict) -> list:
    """Each content held to its pin and kept when it holds; the problems."""
    problems = []
    for package, rel in CONTENT.items():
        at, pin = work / rel, pinned[package]
        with tempfile.TemporaryDirectory() as d:
            if at.is_dir():
                shutil.copytree(at, Path(d) / package, symlinks=True)
            elif at.is_file():
                shutil.copyfile(at, Path(d) / f"{package}.tar")
            else:
                problems.append(f"{package}: the builds left no {at}")
                continue
            gave = digest_of(Path(d), package)
            if gave and gave == (pin[0], pin[1]):
                tar = Path(d) / f"{package}.bundle.tar"
                tar.write_bytes(_bundle(Path(d), package))
                cache.keep(kept, tar, pin)
                print(f"darkfi: {package} holds its pin {pin[0]}; kept in {kept}")
                continue
            problems.append(f"{package}: gives {gave[0] if gave else 'nothing bundled'} "
                            f"({gave[1] if gave else 0} bytes), the lock pins {pin[0]} ({pin[1]} bytes)")
    return problems


def _bundle(where: Path, package: str) -> bytes:
    from nonos_market_catalogue.source_content import bundled
    return bundled(where, package)


def du(path: Path) -> int:
    return sum(f.stat().st_size for f in path.rglob("*") if f.is_file() and not f.is_symlink()) if path.exists() else 0


def run_steps(work: Path, run=subprocess.run, say=print) -> None:
    done = work / ".done"
    done.mkdir(parents=True, exist_ok=True)
    for stamp, cmd in steps(work):
        if (done / stamp).exists():
            say(f"darkfi: {stamp}: done before")
            continue
        t = time.monotonic()
        say(f"darkfi: {stamp}: {' '.join(cmd)}")
        if run(cmd, env=dict(os.environ, RUSTUP_TOOLCHAIN=os.environ.get("RUSTUP_TOOLCHAIN", RUST))).returncode != 0:
            sys.exit(f"darkfi: {stamp} failed; run again to go on from it")
        (done / stamp).touch()
        say(f"darkfi: {stamp}: {time.monotonic() - t:.0f} s, WORK holds {du(work) >> 20} MiB")


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(prog="nonos-darkfi-contents", description=__doc__.split("\n\n")[0])
    ap.add_argument("--work", type=Path, default=Path(os.environ.get("NONOS_DARKFI_WORK", "~/nonos-darkfi")).expanduser())
    ap.add_argument("--cache", type=Path, default=None, help="the source cache (NONOS_LINUX_SOURCES_CACHE)")
    ap.add_argument("--check", action="store_true", help="name what this machine lacks, and build nothing")
    a = ap.parse_args(argv)
    work, kept = a.work.resolve(), (a.cache or cache.where()).resolve()
    work.mkdir(parents=True, exist_ok=True)
    missing = lacking(work)
    for m in missing:
        print(f"darkfi: lacks {m}")
    if a.check or missing:
        print("darkfi: " + ("nothing lacking" if not missing else f"{len(missing)} lacking; nothing built"))
        return 1 if missing else 0
    start = time.monotonic()
    run_steps(work)
    problems = held(work, kept, pins())
    for p in problems:
        print(f"darkfi: {p}")
    print(f"darkfi: {len(CONTENT) - len(problems)} of {len(CONTENT)} contents hold their pins, "
          f"{(time.monotonic() - start) / 3600:.1f} h, WORK holds {du(work) >> 30} GiB")
    return 1 if problems else 0
