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
"""The Kotlin release NONOS compiles with: the newest 2.x release, 2.5.0,
as the kotlin-compiler zip of the JetBrains/kotlin releases on GitHub. Its
sha256 is the one of the kotlin-compiler-2.5.0.zip.sha256 file published
beside it, checked against the bytes before it was written here. The zip
holds the compiler (lib/kotlin-compiler.jar), the scripts of bin/ and the
standard library (lib/kotlin-stdlib.jar) that the programs it makes need
at run time."""

VERSION = "2.5.0"
TOP = "kotlinc"
NAME = f"kotlinc-{VERSION}"
ZIP = f"kotlin-compiler-{VERSION}.zip"
URL = f"https://github.com/JetBrains/kotlin/releases/download/v{VERSION}/{ZIP}"
SHA256 = "eed3e0c994d7588d27f74e80c5623a97118006d78ed2c5bb756af97903815a27"
SIZE = 91490731
