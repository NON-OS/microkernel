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
"""tools/nix/dotnet-sources.json, read and held to its form: the release
(version, date, commit of the VMR), each NuGet package of PACKAGES by the
URL of nuget.org for that version, its size, sha256 and the sha512 NuGet
publishes, and each Nix store path of STORE by attribute and NAR hash."""

import json
import os
import re

TOP = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
PINS = os.path.join(TOP, "tools", "nix", "dotnet-sources.json")
NUGET = "https://api.nuget.org/v3-flatcontainer/"
PACKAGES = ("microsoft.netcore.app.ref", "microsoft.netcore.app.runtime.nativeaot.linux-musl-x64",
            "runtime.linux-musl-x64.microsoft.dotnet.ilcompiler")
STORE = ("gcc_lib", "musl", "openssl", "sdk")
SHA256 = re.compile(r"^[0-9a-f]{64}$")
SHA512 = re.compile(r"^[A-Za-z0-9+/]{86}==$")
SRI = re.compile(r"^sha256-[A-Za-z0-9+/]{43}=$")
STORE_PATH = re.compile(r"^/nix/store/[0-9a-df-np-sv-z]{32}-[A-Za-z0-9+._?=-]+$")


def url(name, version):
    return f"{NUGET}{name}/{version}/{name}.{version}.nupkg"


def form(pins):
    """The problems of the form of PINS, an empty list when there are none."""
    bad = []
    release = pins.get("release", {})
    version = release.get("version", "")
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        bad.append("release: no version x.y.z")
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", release.get("date", "")):
        bad.append("release: no date")
    if not re.fullmatch(r"[0-9a-f]{40}", release.get("commit", "")):
        bad.append("release: no commit of the VMR")
    packages = pins.get("packages", {})
    if tuple(sorted(packages)) != PACKAGES:
        bad.append(f"packages: not the three of {', '.join(PACKAGES)}")
    for name, pin in sorted(packages.items()):
        if pin.get("url") != url(name, version):
            bad.append(f"{name}: not the nuget.org package of {version}")
        if not isinstance(pin.get("size"), int) or pin["size"] <= 0:
            bad.append(f"{name}: no size")
        if not SHA256.match(str(pin.get("sha256"))):
            bad.append(f"{name}: no sha256")
        if not SHA512.match(str(pin.get("sha512"))):
            bad.append(f"{name}: no sha512 of NuGet")
    store = pins.get("store", {})
    if tuple(sorted(store)) != STORE:
        bad.append(f"store: not the four of {', '.join(STORE)}")
    for name, pin in sorted(store.items()):
        if not STORE_PATH.match(str(pin.get("path"))):
            bad.append(f"store {name}: not a store path")
        if not SRI.match(str(pin.get("nar_hash"))):
            bad.append(f"store {name}: no NAR hash")
        if not re.fullmatch(r"[A-Za-z0-9_.-]+", str(pin.get("attr"))):
            bad.append(f"store {name}: no attribute")
    return bad


def load(path=PINS):
    with open(path, encoding="utf-8") as f:
        pins = json.load(f)
    bad = form(pins)
    if bad:
        raise ValueError(f"{path}: " + "; ".join(bad))
    return pins
