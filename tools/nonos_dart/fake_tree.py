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
"""A small sdk tree for the self-test and the tests: a DEPS file of the forms
the real one uses, gn files that name what a runtime build reads, and pins
that hold exactly those entries."""

import copy
import os

DEPS = '''
vars = {
  "dart_root": "sdk",
  "chromium_git": "https://chromium.googlesource.com",
  "zlib_rev": "%(zlib)s",
  "checkout_flute": False,
}
deps = {
  Var("dart_root") + "/third_party/zlib":
      Var("chromium_git") + "/chromium/src/third_party/zlib.git" + "@" + Var("zlib_rev"),
  Var("dart_root") + "/third_party/boringssl/src":
      "https://boringssl.googlesource.com/boringssl.git" + "@" + "%(ssl)s",
  Var("dart_root") + "/third_party/pkg/http": Var("chromium_git") + "/http.git@%(http)s",
  Var("dart_root") + "/third_party/flute": {
    "url": Var("chromium_git") + "/flute.git" + "@" + "%(flute)s",
    "condition": "checkout_flute",
  },
  Var("dart_root") + "/buildtools/linux-x64/clang": {
      "packages": [{"package": "fuchsia/third_party/clang/linux-amd64", "version": "v"}],
      "condition": "host_os == 'linux' and host_cpu == 'x64'",
      "dep_type": "cipd",
  },
  Var("dart_root") + "/buildtools/mac-x64/clang": {
      "packages": [], "condition": "host_os == mac", "dep_type": "cipd",
  },
}
hooks = [{"action": ["python3", "tools/generate.py"]}]
'''
REVS = {"zlib": "1" * 40, "ssl": "2" * 40, "http": "3" * 40, "flute": "4" * 40}
GN = {
    ".gn": 'buildconfig = "//build/config/BUILDCONFIG.gn"\n',
    "build/toolchain/linux/BUILD.gn": 'bin = rebase_path("//buildtools/${host_os}-${host_cpu}/clang/bin")\n'
                                      'mac = rebase_path("//buildtools/mac-x64/clang/bin")\n',
    "runtime/bin/BUILD.gn": 'deps = [ "//third_party/zlib", "//third_party/boringssl", "//third_party/flute" ]\n'
                            'include_dirs = [ "//third_party" ]\n',
    "runtime/vm/flags.cc": '#include "vm/flags.h"\n',
    "third_party/boringssl/BUILD.gn": 'sources = [ "src/crypto/x.c" ]\n',
}
SDK = "a" * 40
HASH = "sha256-" + "A" * 43 + "="
PINS = {
    "release": {"version": "3.14.3", "tag": "3.14.3", "commit": SDK},
    "sdk_zip": {"url": "https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.3/sdk/"
                       "dartsdk-linux-x64-release.zip", "sha256": "0" * 64},
    "sources": {
        SDK: {"path": ".", "url": "https://chromium.googlesource.com/sdk.git", "hash": HASH},
        REVS["zlib"]: {"path": "third_party/zlib", "hash": HASH,
                       "url": "https://chromium.googlesource.com/chromium/src/third_party/zlib.git"},
        REVS["ssl"]: {"path": "third_party/boringssl/src", "hash": HASH,
                      "url": "https://boringssl.googlesource.com/boringssl.git"},
    },
    "replaced": {"buildtools/linux-x64/clang": "the toolchain of the tree"},
}


def make(root):
    """Writes the tree under ROOT; returns (its DEPS text, a copy of PINS)."""
    text = DEPS % REVS
    files = dict(GN, DEPS=text)
    for rel, body in files.items():
        os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
        with open(os.path.join(root, rel), "w", encoding="utf-8") as f:
            f.write(body)
    return text, copy.deepcopy(PINS)
