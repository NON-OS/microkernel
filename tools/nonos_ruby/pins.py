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
"""The CRuby release NONOS builds: the newest stable one in
cache.ruby-lang.org/pub/ruby/index.txt, its .tar.xz and the sha256 that
index gives for it."""

VERSION = "4.0.9"
NAME = f"ruby-{VERSION}"
TARBALL = f"{NAME}.tar.xz"
URL = f"https://cache.ruby-lang.org/pub/ruby/{VERSION.rsplit('.', 1)[0]}/{TARBALL}"
SHA256 = "a8057adb39f51ad6dc3106237504c93dd792bb515837b4fe7817ae21ed7e51f4"
