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
"""tools/nix/dart-sources.json, read and held to its form: the release, the
prebuilt SDK zip by sha256, each git source by commit, path, repository and
Nix tree hash (the sdk itself at path "."), and each cipd entry of DEPS the
build reads with what takes its place."""

import json
import os
import re

TOP = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
PINS = os.path.join(TOP, "tools", "nix", "dart-sources.json")
COMMIT = re.compile(r"^[0-9a-f]{40}$")
SRI = re.compile(r"^sha256-[A-Za-z0-9+/]{43}=$")
SHA256 = re.compile(r"^[0-9a-f]{64}$")
ARCHIVE = "https://storage.googleapis.com/dart-archive/channels/stable/release/"


def form(pins):
    """The problems of the form of PINS, an empty list when there are none."""
    bad = []
    release, zip_ = pins.get("release", {}), pins.get("sdk_zip", {})
    version = release.get("version", "")
    if not re.fullmatch(r"\d+\.\d+\.\d+", version) or release.get("tag") != version:
        bad.append("release: a version x.y.z and a tag of the same text")
    if zip_.get("url") != f"{ARCHIVE}{version}/sdk/dartsdk-linux-x64-release.zip":
        bad.append("sdk_zip: not the x64 Linux SDK of the release")
    if not SHA256.match(zip_.get("sha256", "")):
        bad.append("sdk_zip: no sha256")
    paths = []
    for commit, pin in sorted(pins.get("sources", {}).items()):
        if not COMMIT.match(commit):
            bad.append(f"{commit}: not a commit")
        if not str(pin.get("url", "")).startswith("https://"):
            bad.append(f"{commit}: no https repository")
        if not SRI.match(str(pin.get("hash"))):
            bad.append(f"{commit}: no tree hash")
        paths.append(pin.get("path"))
    if paths.count(".") != 1:
        bad.append("sources: not one sdk (path \".\")")
    if len(set(paths)) != len(paths):
        bad.append("sources: one path pinned twice")
    sdk = [c for c, p in pins.get("sources", {}).items() if p.get("path") == "."]
    if sdk and release.get("commit") != sdk[0]:
        bad.append("release: the commit is not that of the sdk pin")
    for path, why in sorted(pins.get("replaced", {}).items()):
        if not isinstance(why, str) or not why.strip():
            bad.append(f"replaced {path}: no reason")
    return bad


def load(path=PINS):
    with open(path, encoding="utf-8") as f:
        pins = json.load(f)
    bad = form(pins)
    if bad:
        raise ValueError(f"{path}: " + "; ".join(bad))
    return pins


def by_path(pins):
    return {p["path"]: dict(p, commit=c) for c, p in pins["sources"].items()}
