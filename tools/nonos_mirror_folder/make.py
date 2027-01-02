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

"""Making each file of the mirror folder: an app image by the command its
page gives (docs/market/app-images-build.md, app-images-toolchains.md), a
source content from the cache the seal reads, the seal's package folder, or
upstream's release."""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from . import pins
from .pins import ROOT

RELEASE = "v3.20"

# Each image's recipe, as its page gives the command; the entry's box holds
# the same mask and program, and the build is held to the entry's measurement.
IMAGES = {
    "libreoffice": ["--release", "v3.25", "--with", "font-noto", "--with", "font-liberation",
                    "--mask", "WAYLAND FILES_HOME FILES_USER EXEC",
                    "--program", "/usr/lib/libreoffice/program/soffice.bin",
                    "--files", str(ROOT / "userland/capsule_market/image-files/libreoffice")],
    "gcc": ["--release", "v3.25", "--with", "g++", "--with", "musl-dev", "--with", "binutils", "--with", "make",
            "--mask", "FILES_HOME EXEC TTY", "--program", "/usr/bin/gcc"],
    "python3": ["--release", "v3.25", "--with", "py3-pip",
                "--mask", "FILES_HOME EXEC TTY", "--program", "/usr/bin/python3.14"],
    "nodejs": ["--release", "v3.25", "--with", "npm",
               "--mask", "FILES_HOME EXEC TTY JIT", "--program", "/usr/bin/node"],
    "go": ["--release", "v3.25", "--with", "musl-dev", "--with", "binutils", "--with", "gcc",
           "--mask", "FILES_HOME EXEC TTY", "--program", "/usr/lib/go/bin/go", "--go-std"],
    "rust": ["--release", "v3.25", "--with", "cargo", "--with", "musl-dev", "--with", "gcc", "--with", "make",
             "--mask", "FILES_HOME EXEC TTY", "--program", "/usr/bin/rustc",
             "--vendor", "ripgrep@15.2.0=" + str(ROOT / "tools/nix/locks/ripgrep-15.2.0.Cargo.lock")],
    "clang23": ["--release", "v3.25", "--with", "lld23", "--with", "musl-dev", "--with", "binutils",
                "--with", "gcc", "--mask", "FILES_HOME EXEC TTY", "--program", "/usr/lib/llvm23/bin/clang++"],
    "telegram-desktop": ["--release", "v3.23", "--mask", "WAYLAND FILES_HOME NET_ANON",
                         "--program", "/usr/bin/Telegram"],
}
def release_of(package: str) -> str:
    """The Alpine release `package`'s image is built from."""
    args = IMAGES[package]
    return args[args.index("--release") + 1] if "--release" in args else RELEASE


DARKFI = "tools/nonos-darkfi-contents (docs/using/darkfi.md), which keeps it in the source cache"


def image_command(package: str, out: Path, cache: Path, mirror: str = None, kept: str = None) -> list:
    """The build of `package`'s image; with `kept`, held to its committed
    entry, a pinned version Alpine no longer lists taken from that tree."""
    held = ["--pinned", str(ROOT / pins.IMAGES / f"linux.nonos-image-{package}.json"), "--kept", kept] if kept else []
    return [sys.executable, "-m", "nonos_linux_pack", "image", "--package", package, *IMAGES[package],
            "--out", str(out), "--cache", str(cache), *(["--mirror", mirror] if mirror else []), *held]


def image(package: str, linux: Path, cache: Path, run=subprocess.run, mirror: str = None, kept: str = None) -> None:
    """Build `package`'s image and put its .image and .chunks in `linux`."""
    with tempfile.TemporaryDirectory() as d:
        if run(image_command(package, Path(d), cache, mirror, kept), cwd=ROOT / "tools").returncode != 0:
            return
        for made in Path(d).iterdir():
            if made.suffix in (".image", ".chunks"):
                shutil.copyfile(made, linux / made.name)


def content(f, linux: Path, places: list, recipe, run=subprocess.run) -> None:
    """Put the content `f` names in `linux`: from the first of `places` that
    holds <B>.tar, else, for a recipe of upstream's release, from upstream."""
    for place in places:
        if place and (Path(place) / f.name).is_file():
            shutil.copyfile(Path(place) / f.name, linux / f.name)
            return
    if recipe is not None and "asset" in recipe:
        with tempfile.TemporaryDirectory() as d:
            run([sys.executable, str(ROOT / "tools/nonos-source-asset"), "--package", f.package,
                 "--out", d, "--package-out", str(linux)], cwd=ROOT)


def how(f) -> str:
    """The command that makes `f`, for a line that names it missing."""
    if f.where == pins.INDEX:
        return (f"keep the copy the mirror serves now: the committed signed index ({pins.INDEX}) still "
                "lists it, until the seal signs the release that replaced it")
    if f.kind != "content":
        return "tools/nonos-mirror-folder --out DIR, which runs: python3 -m nonos_linux_pack image --package " \
               f"{f.package} " + " ".join(f"'{a}'" if " " in a else a for a in IMAGES.get(f.package, []))
    if f.package.startswith("darkfi-"):
        return DARKFI
    return (f"tools/nonos-source-asset --package {f.package} --package-out DIR/linux; when it gives another "
            "content, the lock moves to it only by --write-lock, once the owner approves")
