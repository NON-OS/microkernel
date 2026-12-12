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
"""The Elixir release NONOS builds: 1.20.5, a release the hex.pm builds of
Elixir name for OTP 28, as the source archive of its tag. The release page
of elixir-lang/elixir publishes no source tarball of its own and no
checksum of one: the source is the archive github.com generates of the tag,
elixir-1.20.5.tar.gz, and distfiles.gentoo.org keeps a copy of that archive
under the same name. The gentoo copy is the output of `git archive
--format=tar --prefix=elixir-1.20.5/` of the tag, fetched over git, then
`gzip -n`, byte for byte: SHA256 is the sha256 of those bytes. Each place is
tried in turn and every one is held to SHA256; the gentoo copy comes first,
as its bytes are the ones checked, and a Nix fetch takes the places in the
same order (a fetch that gets other bytes stops there)."""

VERSION = "1.20.5"
NAME = f"elixir-{VERSION}"
TARBALL = f"{NAME}.tar.gz"
URLS = (
    f"https://distfiles.gentoo.org/distfiles/c0/{TARBALL}",
    f"https://github.com/elixir-lang/elixir/archive/refs/tags/v{VERSION}.tar.gz",
)
SHA256 = "3d99f2e129418800817e0e5a3ce4812c34537a32d50e37578189e90c79de7062"
# The OTP release this Elixir is compiled and run with (userland/nonos_erlang).
OTP = "28"
