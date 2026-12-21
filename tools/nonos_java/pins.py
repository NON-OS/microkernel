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
"""The OpenJDK release NONOS builds, and the JDK that builds it.

The source is the upstream tree as Debian packs it: the orig tarball of
openjdk-25 25.0.5+8-1, whose sha256 is the one in
openjdk-25_25.0.5+8-1.dsc. The boot JDK is the x86_64-linux build of
25.0.2 from download.java.net, with the sha256 in the .sha256 file beside
it: it compiles the Java code and runs jmod and jlink on the build
machine, and no byte of it goes into a NONOS program. zlib is the
release userland/nonos_cpython/build.sh pins, from the same GitHub release
it names: the Debian tarball leaves out the copy OpenJDK carries
(bundled_zlib.py). libffi is the release userland/nonos_cpython/build.sh
pins too: the Zero VM calls native methods through it, and
userland/nonos_java/libffi.sh builds it on the NONOS C library."""

FEATURE = 25
VERSION = "25.0.5+8"
SRC_NAME = f"openjdk-{FEATURE}-{VERSION}"
SRC_TARBALL = f"openjdk-{FEATURE}_{VERSION}.orig.tar.xz"
SRC_URL = f"https://deb.debian.org/debian/pool/main/o/openjdk-{FEATURE}/{SRC_TARBALL}"
SRC_SHA256 = "bacc6c3e249011cbb759e90af568b647b1c4ae1581f6248974f53e5a549ed7a7"

BOOT_VERSION = "25.0.2"
BOOT_NAME = f"jdk-{BOOT_VERSION}"
BOOT_TARBALL = f"openjdk-{BOOT_VERSION}_linux-x64_bin.tar.gz"
BOOT_URL = ("https://download.java.net/java/GA/jdk25.0.2/"
            f"b1e0dfa218384cb9959bdcb897162d4e/10/GPL/{BOOT_TARBALL}")
BOOT_SHA256 = "555ce0821e4fe175ea50d54518cd6fbece9663c1998de529bc6ce429534457df"

ZLIB_VERSION = "1.3.1"
ZLIB_NAME = f"zlib-{ZLIB_VERSION}"
ZLIB_TARBALL = f"{ZLIB_NAME}.tar.gz"
ZLIB_URL = f"https://github.com/madler/zlib/releases/download/v{ZLIB_VERSION}/{ZLIB_TARBALL}"
ZLIB_SHA256 = "9a93b2b7dfdac77ceba5a558a580e74667dd6fede4585b91eefb60f03b72df23"

LIBFFI_VERSION = "3.5.2"
LIBFFI_NAME = f"libffi-{LIBFFI_VERSION}"
LIBFFI_TARBALL = f"{LIBFFI_NAME}.tar.gz"
LIBFFI_URL = f"https://github.com/libffi/libffi/releases/download/v{LIBFFI_VERSION}/{LIBFFI_TARBALL}"
LIBFFI_SHA256 = "f3a3082a23b37c293a4fcd1053147b371f2ff91fa7ea1b2a52e335676bac82dc"
