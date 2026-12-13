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
"""The .NET NativeAOT probe (docs/proposals/native-runtimes-dotnet.md, unit
N1), pinned in tools/nix/dotnet-sources.json: three NuGet packages of one
.NET release, each held to its sha256 before anything in it is read, and
the Nix store paths of the nixpkgs of flake.lock that run the compilers on
the build machine, each held to the NAR hash of its content. agree.py holds
the unpacked packages to one release and one commit of the VMR."""
