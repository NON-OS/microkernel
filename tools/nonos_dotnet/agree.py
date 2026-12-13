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
"""The three unpacked packages are of the release and the VMR commit of the
pins: the nuspec of each names its package, the version and the commit;
the ilc binary carries that version and commit as its own; the NativeAOT
pack names the commit and version in Microsoft.NETCore.App.versions.txt
and holds each file the link of the probe reads (NATIVE)."""

import glob
import os
import re
import xml.etree.ElementTree as ET

ILC = os.path.join("tools", "ilc")
ILC_PACKAGE = "runtime.linux-musl-x64.microsoft.dotnet.ilcompiler"
RID = os.path.join("runtimes", "linux-musl-x64")
NATIVE = ("libbootstrapper.o", "libRuntime.WorkstationGC.a", "libeventpipe-disabled.a",
          "libstandalonegc-disabled.a", "libRuntime.VxsortEnabled.a", "libaotminipal.a",
          "libstdc++compat.a", "libSystem.Native.a", "System.Private.CoreLib.dll")


def nuspec(text):
    """(id, version, repository commit) of the nuspec TEXT."""
    root = ET.fromstring(text)
    found = {}
    for e in root.iter():
        found.setdefault(e.tag.rsplit("}", 1)[-1], e)
    get = lambda tag: (found[tag].text or "").strip() if tag in found else ""
    repo = found.get("repository")
    return get("id"), get("version"), repo.get("commit", "") if repo is not None else ""


def spec_problems(name, text, release):
    try:
        pid, version, commit = nuspec(text)
    except ET.ParseError as e:
        return [f"{name}: the nuspec is not XML: {e}"]
    bad = []
    if pid.lower() != name:
        bad.append(f"{name}: the nuspec names {pid}")
    if version != release["version"]:
        bad.append(f"{name}: the nuspec is of {version}, the pin of {release['version']}")
    if commit != release["commit"]:
        bad.append(f"{name}: the nuspec is of the commit {commit or 'none'}")
    return bad


def ilc_problems(data, release):
    """The ilc binary holds VERSION[-label]+COMMIT, its own version."""
    want = re.escape(release["version"].encode()) + rb"(?:-[0-9A-Za-z.]+)?\+" + re.escape(release["commit"].encode())
    if not re.search(rb"(?<![0-9.])" + want, data):
        return [f"ilc does not carry {release['version']}+{release['commit']}"]
    return []


def pack_problems(root, versions, release):
    bad = []
    if versions.split() != [release["commit"], release["version"]]:
        bad.append(f"the NativeAOT pack is of {' '.join(versions.split()) or 'nothing'}")
    for f in NATIVE:
        if not os.path.isfile(os.path.join(root, RID, "native", f)):
            bad.append(f"the NativeAOT pack lacks native/{f}")
    return bad


def problems(pins, dirs):
    """What keeps the unpacked packages (DIRS, by name) from the pins."""
    release, bad = pins["release"], []
    for name in sorted(pins["packages"]):
        specs = glob.glob(os.path.join(dirs[name], "*.nuspec"))
        if len(specs) != 1:
            bad.append(f"{name}: not one nuspec")
            continue
        with open(specs[0], encoding="utf-8") as f:
            bad += spec_problems(name, f.read(), release)
    ilc = dirs[ILC_PACKAGE]
    with open(os.path.join(ilc, ILC), "rb") as f:
        bad += ilc_problems(f.read(), release)
    aot = dirs["microsoft.netcore.app.runtime.nativeaot.linux-musl-x64"]
    with open(os.path.join(aot, "Microsoft.NETCore.App.versions.txt"), encoding="ascii") as f:
        bad += pack_problems(aot, f.read(), release)
    return bad
