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
"""The GHC release NONOS builds and the archives its build reads, each a
file of downloads.haskell.org held to a sha256. The sha256 of each release
file is the one the SHA256SUMS list of its release directory gives; the
source tarball is also the one nixpkgs pins for ghc 9.10.3. The bootstrap
sources of hadrian are not in a SHA256SUMS list: their sha256 is that of the
file fetched once and kept here."""

VERSION = "9.10.3"
NAME = f"ghc-{VERSION}"
BASE = "https://downloads.haskell.org/~ghc"
# The compiler that builds hadrian and the stage 1 cross compiler: the
# hadrian bootstrap plans of the release stop at 9.8, and the static build
# of musl runs on any x86_64 Linux build machine.
BOOT = "9.8.1"


class Archive:
    def __init__(self, file, url, sha256):
        self.file, self.url, self.sha256 = file, url, sha256


ARCHIVES = {
    "src": Archive(
        f"{NAME}-src.tar.xz", f"{BASE}/{VERSION}/{NAME}-src.tar.xz",
        "d266864b9e0b7b741abe8c9d6a790d7c01c21cf43a1419839119255878ebc59a"),
    "testsuite": Archive(
        f"{NAME}-testsuite.tar.xz", f"{BASE}/{VERSION}/{NAME}-testsuite.tar.xz",
        "9bba4fbbe56e76f9f0cc1e35f5d01b82018e1e96d37706e4d339ecdd62ff3f80"),
    "boot": Archive(
        f"ghc-{BOOT}-x86_64-alpine3_12-linux-static-int_native.tar.xz",
        f"{BASE}/{BOOT}/ghc-{BOOT}-x86_64-alpine3_12-linux-static-int_native.tar.xz",
        "379d512bb90cd35215097c97114fe62e61333f4e8fe9b68d60a1f824685b2303"),
    "hadrian": Archive(
        f"hadrian-bootstrap-sources-{BOOT}.tar.gz",
        f"{BASE}/{VERSION}/hadrian-bootstrap-sources/hadrian-bootstrap-sources-{BOOT}.tar.gz",
        "eec7233763bc31801fcbc996edc9c1f5abae707c1661deb8b22f0a7c2780b5e9"),
}
