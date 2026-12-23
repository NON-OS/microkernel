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
"""Keys for one run, made for it outside the repository and deleted with it.
No key of a person or of a release is asked for or read."""

import os
import shutil
from pathlib import Path


def outside(folder, tree):
    """`folder` made absolute, or an error when it lies in the repository."""
    folder, tree = Path(folder).resolve(), Path(tree).resolve()
    if folder == tree or tree in folder.parents:
        raise ValueError(f"{folder} lies in the repository, where a key must never be written")
    return folder


class Keys:
    """The files of the scratch keys in `folder`; `make` writes them."""

    def __init__(self, folder):
        self.folder = folder
        self.ed25519, self.ed25519_pub = folder / "ed25519.seed", folder / "ed25519.pub"
        self.mldsa65, self.mldsa65_pub = folder / "mldsa65.seed", folder / "mldsa65.pub"
        self.policy, self.policy_pub = folder / "policy.pem", folder / "policy.pub"
        self.enroll = folder / "enroll_key.bin"

    def make(self, sh, capsule_sign):
        self.folder.mkdir(mode=0o700)
        for path in (self.ed25519, self.enroll):
            with open(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "wb") as f:
                f.write(os.urandom(32))
        sh([capsule_sign, "keygen", "--alg", "mldsa65", "--out", self.folder / "mldsa65"])
        sh(["openssl", "ecparam", "-name", "prime256v1", "-genkey", "-noout", "-out", self.policy])
        der = self.folder / "policy.der"
        sh(["openssl", "ec", "-in", self.policy, "-pubout", "-outform", "DER", "-out", der])
        # The point is the last 64 bytes of the DER public key, after the 0x04.
        self.policy_pub.write_bytes(der.read_bytes()[-64:])

    def delete(self):
        shutil.rmtree(self.folder)
