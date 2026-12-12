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
"""The OCaml release NONOS builds: the newest 5.x release, 5.5.2, its
.tar.gz and the sha256 of that file. The same bytes are the file of
caml.inria.fr/pub/distrib, held there to the SHA512SUM list of the release,
and the orig tarball of deb.debian.org; each is tried in turn and every one
is held to SHA256. The ocaml-5.5.2.tar.gz of the GitHub releases is another
archive (5016844 bytes, not the 6617995 of these), so it is not a place."""

VERSION = "5.5.2"
NAME = f"ocaml-{VERSION}"
TARBALL = f"{NAME}.tar.gz"
URLS = (
    f"https://caml.inria.fr/pub/distrib/ocaml-{VERSION.rsplit('.', 1)[0]}/{TARBALL}",
    f"https://deb.debian.org/debian/pool/main/o/ocaml/ocaml_{VERSION}.orig.tar.gz",
)
SHA256 = "0b2fa96469edb7dd770afba8bcab72808ebb308fe5d3b9379f42d7956523fa86"
# The sha512 the SHA512SUM file of caml.inria.fr gives for the tarball.
SHA512 = (
    "22ea89c594cbadee093242c7b1761ecc6a741f599a2ffe88e290c93bef5f5a83"
    "6450b68a1da9f714094d9d7806f6b83d6bc4787ad455227aeae5fbc5febc38d0"
)
