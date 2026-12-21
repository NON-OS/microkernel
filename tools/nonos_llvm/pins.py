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

# The full source tree of the same release, for the test suite of SQLite
# itself: its src/ and ext/, the test/ scripts and the tool/ that generates
# the amalgamation testfixture is built from.
SQLITE_SRC_NAME = f"sqlite-src-{SQLITE_VERSION}"
SQLITE_SRC_ZIP = f"{SQLITE_SRC_NAME}.zip"
SQLITE_SRC_URL = f"https://www.sqlite.org/2025/{SQLITE_SRC_ZIP}"
SQLITE_SRC_SHA256 = "b7b4dc060f36053902fb65b344bbbed592e64b2291a26ac06fe77eec097850e9"
SQLITE_SRC_SHA3_256 = "9795132ebaccbcf85d992fa9779699cba9807b3463707d0ad8853d3ac8392e7c"

# Tcl, which testfixture is: the interpreter the SQLite test scripts are
# written for, linked with SQLite and its test commands.
TCL_VERSION = "8.6.16"
TCL_NAME = f"tcl{TCL_VERSION}"
TCL_TARBALL = f"{TCL_NAME}-src.tar.gz"
TCL_URL = f"https://downloads.sourceforge.net/project/tcl/Tcl/{TCL_VERSION}/{TCL_TARBALL}"
TCL_SHA256 = "91cb8fa61771c63c262efb553059b7c7ad6757afa5857af6265e4b0bdc2a14a5"

# zlib, which the zipfile extension of testfixture links: the release and
# bytes userland/nonos_cpython/build.sh builds for the same C library.
ZLIB_VERSION = "1.3.1"
ZLIB_TARBALL = f"zlib-{ZLIB_VERSION}.tar.gz"
ZLIB_URL = f"https://github.com/madler/zlib/releases/download/v{ZLIB_VERSION}/{ZLIB_TARBALL}"
ZLIB_SHA256 = "9a93b2b7dfdac77ceba5a558a580e74667dd6fede4585b91eefb60f03b72df23"
