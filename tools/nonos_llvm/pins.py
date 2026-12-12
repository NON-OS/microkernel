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
"""What userland/nonos_llvm builds from and what cc-test compiles, each held
to the sha256 pinned here.

LLVM is the release tools/nix/pins.nix takes its toolchain from
(llvmPackages_21), as the one project tarball the release publishes; the
same bytes userland/nonos_libcxx/build.sh checks and tools/nix/capsules.nix
fetches. The SQLite amalgamation is the release userland/nonos_cpython
builds its sqlite3 module from, as the zip sqlite.org publishes."""

LLVM_VERSION = "21.1.8"
LLVM_NAME = f"llvm-project-{LLVM_VERSION}.src"
LLVM_TARBALL = f"{LLVM_NAME}.tar.xz"
LLVM_URL = f"https://github.com/llvm/llvm-project/releases/download/llvmorg-{LLVM_VERSION}/{LLVM_TARBALL}"
LLVM_SHA256 = "4633a23617fa31a3ea51242586ea7fb1da7140e426bd62fc164261fe036aa142"
# The trees of the tarball the cross build reads; tests, unit tests and
# documentation are left in the tarball.
LLVM_TREES = ("cmake", "llvm", "clang", "lld", "third-party", "libunwind/include")
LLVM_SKIP = ("llvm/test", "llvm/unittests", "llvm/docs", "clang/test", "clang/unittests",
             "clang/docs", "clang/www", "lld/test", "third-party/benchmark")

SQLITE_VERSION = "3500400"
SQLITE_NAME = f"sqlite-amalgamation-{SQLITE_VERSION}"
SQLITE_ZIP = f"{SQLITE_NAME}.zip"
SQLITE_URL = f"https://www.sqlite.org/2025/{SQLITE_ZIP}"
SQLITE_SHA256 = "1d3049dd0f830a025a53105fc79fd2ab9431aea99e137809d064d8ee8356b032"
# The SHA3-256 of the same file, the digest the download page of sqlite.org
# lists for a release.
SQLITE_SHA3_256 = "f131b68e6ba5fb891cc13ebb5ff9555054c77294cb92d8d1268bad5dba4fa2a1"
# The files of the zip cc-test compiles, and nothing else is taken from it.
SQLITE_FILES = ("sqlite3.c", "sqlite3.h", "sqlite3ext.h", "shell.c")
