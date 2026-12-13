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
"""The sources of the Dart VM AOT runtime (docs/proposals/native-runtimes-dart.md,
unit D1), pinned in tools/nix/dart-sources.json: the dart-lang/sdk repository
at the tag of one stable release and each repository of its DEPS file that
the build of dart_precompiled_runtime reads, by commit and Nix tree hash, and
the prebuilt SDK zip of the same release by sha256. check.py refuses a DEPS
entry the build reads and the pins leave out; no gclient fetch is made."""
