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
"""R 4.6.2 and the libraries userland/nonos_r links into it, each a file
held to a sha256. R is the orig tarball of the Debian package r-base
4.6.2-2, no Debian patch applied; pcre2 and curl are the orig tarballs of
Debian 13 with the patch sets Debian 13 ships for them; the sha256 of each
is the one the Checksums-Sha256 of its dsc file gives. zlib, xz, bzip2 and OpenSSL are the
pins of userland/nonos_cpython/build.sh, the same bytes. libc++ comes from
the LLVM tarball of tools/nonos_llvm/pins.py, not pinned twice."""

VERSION = "4.6.2"
NAME = f"R-{VERSION}"
DEBIAN = "https://deb.debian.org/debian/pool/main"


class Archive:
    def __init__(self, file, url, sha256, top):
        self.file, self.url, self.sha256, self.top = file, url, sha256, top


def debian(src, file, sha256, top):
    return Archive(file, f"{DEBIAN}/{src[0]}/{src}/{file}", sha256, top)


ARCHIVES = {
    "r": debian("r-base", "r-base_4.6.2.orig.tar.xz",
                "558d569edc9eeb96a104347495200c544df5fab3679c1410e4ad358044829644", NAME),
    "pcre2": debian("pcre2", "pcre2_10.46.orig.tar.gz",
                    "8d28d7f2c3b970c3a4bf3776bcbb5adfc923183ce74bc8df1ebaad8c1985bd07", "pcre2-10.46"),
    "pcre2-diff": debian("pcre2", "pcre2_10.46-1~deb13u3.diff.gz",
                         "28734c85365f431a4494c2efe2cdb42ed432673f962e421826f3c3b7aa76c4cf", ""),
    "curl": debian("curl", "curl_8.14.1.orig.tar.gz",
                   "6766ada7101d292b42b8b15681120acd68effa4a9660935853cf6d61f0d984d4", "curl-8.14.1"),
    "curl-debian": debian("curl", "curl_8.14.1-2+deb13u7.debian.tar.xz",
                          "e0f627ee2b9ae61078b2835edc25c8b94a0b57e180a1bc72dd8636ef260c370b", "debian"),
    "zlib": Archive("zlib-1.3.1.tar.gz",
                    "https://github.com/madler/zlib/releases/download/v1.3.1/zlib-1.3.1.tar.gz",
                    "9a93b2b7dfdac77ceba5a558a580e74667dd6fede4585b91eefb60f03b72df23", "zlib-1.3.1"),
    "xz": Archive("xz-5.8.1.tar.gz",
                  "https://github.com/tukaani-project/xz/releases/download/v5.8.1/xz-5.8.1.tar.gz",
                  "507825b599356c10dca1cd720c9d0d0c9d5400b9de300af00e4d1ea150795543", "xz-5.8.1"),
    "bzip2": Archive("bzip2-1.0.8.tar.gz", "https://sourceware.org/pub/bzip2/bzip2-1.0.8.tar.gz",
                     "ab5a03176ee106d3f0fa90e381da478ddae405918153cca248e682cd0c4a2269", "bzip2-1.0.8"),
    "openssl": Archive(
        "openssl-3.5.10.tar.gz",
        "https://github.com/openssl/openssl/releases/download/openssl-3.5.10/openssl-3.5.10.tar.gz",
        "809c73022dfbda5dc7c6c6908cb838d59cbbace61c02f4e6b5cbf0b3c456ca03", "openssl-3.5.10"),
}

# The trees unpacked, in this order, each under its top directory; the two
# patch sets are read where source.py applies them.
TREES = ("r", "pcre2", "curl", "curl-debian", "zlib", "xz", "bzip2", "openssl")

# The symbolic links of the R tarball: the recommended packages, which the
# build leaves out, and a package directory of reg-packages.R, a skip line.
# None is made; any other link in any tarball is refused.
PASSED_LINKS = frozenset(
    [f"{NAME}/src/library/Recommended/{p}.tgz" for p in (
        "cluster", "class", "survival", "MASS", "codetools", "lattice", "Matrix", "nlme",
        "mgcv", "rpart", "KernSmooth", "boot", "foreign", "nnet", "spatial")]
    + [f"{NAME}/tests/Pkgs/pkgA",
       "debian/tests/build-using-libcurl-gnutls", "debian/tests/build-using-libcurl-openssl"])
