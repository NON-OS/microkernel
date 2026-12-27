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
"""The Zig release NONOS programs are built with: one binary tarball for
each build machine it runs on, and the sha256 ziglang.org/download/index.json
gives for it. Each emits the same code for NONOS; the build machine is not
the machine built for."""

import platform

VERSION = "0.17.1"

# (system, machine) as platform.uname() names the build machine: the Zig
# tarball for it and its sha256.
RELEASES = {
    ("Linux", "x86_64"): ("x86_64-linux", "3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a"),
    ("Darwin", "arm64"): ("aarch64-macos", "75f1bc7a1e9852f17ec9a0c1895f767c4ec56d46bc8a834920eece1d0359dd8d"),
}


def release(system=None, machine=None):
    """(name, tarball, url, sha256) of the Zig that runs on this build
    machine, or on the one named; refused for a machine with no pin."""
    system = system or platform.system()
    machine = machine or platform.machine()
    try:
        host, sha = RELEASES[(system, machine)]
    except KeyError:
        known = ", ".join(f"{s} {m}" for s, m in RELEASES)
        raise SystemExit(f"nonos_zig: no Zig release is pinned for {system} {machine} ({known})") from None
    name = f"zig-{host}-{VERSION}"
    tarball = f"{name}.tar.xz"
    return name, tarball, f"https://ziglang.org/download/{VERSION}/{tarball}", sha


# The source release of the same version: the library with the tests and
# the test data the std suite reads, which the binary release leaves out.
SRC_NAME = f"zig-{VERSION}"
SRC_TARBALL = f"{SRC_NAME}.tar.xz"
SRC_URL = f"https://ziglang.org/download/{VERSION}/{SRC_TARBALL}"
SRC_SHA256 = "1e89bf06610b769a8c77676c6c8d54b093a0db60f4891f2f91014829012f0e24"
