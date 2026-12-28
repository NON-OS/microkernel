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
"""A downloaded release holds only as published: the eight assets under both
sums, a bundle whose every file is in both bundle sums and in provenance.json,
and no member that leaves bundle/ or is a link. Each test lays out a release
the way ci-release-artifacts.yml does, then changes one thing."""

import hashlib
import importlib.util
import io
import json
import os
import subprocess
import tarfile
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("release_verify", os.path.join(HERE, "..", "..", "nonos-ci", "release_verify.py"))
rv = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(rv)

FILES = {"build/kernel.elf": b"\x7fELF kernel", "nonos-data/trust/anchor.pub": b"public anchor"}


def b3(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


def pack(path, files, extra=None):
    with tarfile.open(path, "w:gz") as tar:
        for name, data in files.items():
            info = tarfile.TarInfo(f"bundle/{name}")
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))
        if extra:
            tar.addfile(extra, io.BytesIO(b"") if extra.isfile() else None)


def lay(d, files=FILES, extra=None, commit="c" * 40):
    pack(os.path.join(d, rv.ASSETS[0]), files, extra)
    rows = [{"path": p, "status": "present", "sha256": hashlib.sha256(v).hexdigest(), "blake3": b3(v)} for p, v in sorted(files.items())]
    for name, field in (("BUNDLE-SHA256SUMS", "sha256"), ("BUNDLE-BLAKE3SUMS", "blake3")):
        with open(os.path.join(d, name), "w") as f:
            f.write("".join(f"{r[field]}  {r['path']}\n" for r in rows))
    with open(os.path.join(d, "provenance.json"), "w") as f:
        json.dump({"schema": rv.SCHEMA, "commit": commit, "artifacts": rows}, f)
    for name in rv.ASSETS[4:]:
        with open(os.path.join(d, name), "wb") as f:
            f.write(name.encode())
    sums(d)


def sums(d):
    subprocess.run(f"sha256sum {' '.join(rv.ASSETS)} > SHA256SUMS && b3sum {' '.join(rv.ASSETS)} > BLAKE3SUMS",
                   shell=True, cwd=d, check=True)


class ReleaseVerify(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.d = self.tmp.name

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_release_laid_out_as_published_holds(self):
        lay(self.d)
        self.assertEqual(rv.verify(self.d), [])

    def test_a_changed_asset_fails_both_sums(self):
        lay(self.d)
        with open(os.path.join(self.d, "verifier.wasm"), "ab") as f:
            f.write(b"x")
        self.assertEqual(len(rv.verify(self.d)), 2)

    def test_a_bundle_file_no_sums_line_names_fails(self):
        lay(self.d)
        pack(os.path.join(self.d, rv.ASSETS[0]), dict(FILES, **{"build/extra": b"unlisted"}))
        sums(self.d)
        self.assertIn("bundle/build/extra: in the bundle, not in BUNDLE-SHA256SUMS", rv.verify(self.d))

    def test_a_bundle_blake3_line_of_another_file_fails(self):
        lay(self.d)
        path = os.path.join(self.d, "BUNDLE-BLAKE3SUMS")
        lines = open(path).read().splitlines()
        lines[0] = "0" * 64 + lines[0][64:]
        open(path, "w").write("\n".join(lines) + "\n")
        sums(self.d)
        self.assertEqual(rv.verify(self.d), ["bundle/build/kernel.elf: blake3 differs"])

    def test_sums_over_another_set_of_assets_fail(self):
        lay(self.d)
        with open(os.path.join(self.d, "SHA256SUMS"), "a") as f:
            f.write("0" * 64 + "  nonos.img\n")
        self.assertEqual(rv.verify(self.d), ["SHA256SUMS does not name exactly the 8 assets"])

    def test_a_member_outside_bundle_or_a_link_is_refused(self):
        for extra in (tarfile.TarInfo("bundle/../escape"), tarfile.TarInfo("bundle/link")):
            if extra.name.endswith("link"):
                extra.type, extra.linkname = tarfile.SYMTYPE, "/etc/passwd"
            lay(self.d, extra=extra)
            self.assertTrue(any("not a plain file or directory under bundle/" in b for b in rv.verify(self.d)), extra.name)

    def test_provenance_that_names_other_digests_or_schema_fails(self):
        lay(self.d)
        path = os.path.join(self.d, "provenance.json")
        prov = json.load(open(path))
        prov["artifacts"][0]["sha256"] = "0" * 64
        prov["schema"] = "nonos.release.provenance.v1"
        json.dump(prov, open(path, "w"))
        sums(self.d)
        self.assertEqual(len(rv.verify(self.d)), 2)

    def test_the_tag_must_name_the_commit_provenance_names(self):
        lay(self.d, commit="d" * 40)
        self.assertEqual(len(rv.verify(self.d, tag="no-such-tag")), 1)

    @classmethod
    def setUpClass(cls):
        # Throwaway keys, as the release key holder's would be made.
        cls.keys = tempfile.TemporaryDirectory()
        for name in ("release", "other"):
            subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", name,
                            "-f", os.path.join(cls.keys.name, name)], check=True)

    @classmethod
    def tearDownClass(cls):
        cls.keys.cleanup()

    def key(self, name):
        return os.path.join(self.keys.name, name)

    def signers(self, namespaces="git,nonos-receipt,nonos-image"):
        """The signers file the key holder commits, naming the release key."""
        with open(self.key("release") + ".pub") as f:
            kind, pub = f.read().split()[:2]
        path = os.path.join(self.keys.name, "allowed")
        with open(path, "w") as f:
            f.write(f'# the release key\nrelease@nonos namespaces="{namespaces}" {kind} {pub}\n')
        return path

    def sign(self, key="release", namespace=rv.NAMESPACE):
        sig = os.path.join(self.d, rv.IMAGE_SIG)
        if os.path.exists(sig):
            os.remove(sig)
        subprocess.run(["ssh-keygen", "-Y", "sign", "-q", "-f", self.key(key), "-n", namespace,
                        os.path.join(self.d, rv.IMAGE_SUMS[0])], check=True, capture_output=True)

    def seal(self, *names):
        """The image files and their sums, as the seal writes them, signed as
        the release key holder signs them."""
        for n in names:
            with open(os.path.join(self.d, n), "wb") as f:
                f.write(n.encode() * 3)
        subprocess.run(f"sha256sum {' '.join(names)} > {rv.IMAGE_SUMS[0]} && b3sum {' '.join(names)} > {rv.IMAGE_SUMS[1]}",
                       shell=True, cwd=self.d, check=True)
        self.sign()

    def check(self, signers=None):
        return rv.verify(self.d, signers=signers or self.signers())

    def test_the_sealed_image_and_its_signed_sums_hold(self):
        lay(self.d)
        self.seal("nonos.img", "nonos.iso")
        self.assertEqual(self.check(), [])

    def test_a_changed_image_fails_both_image_sums(self):
        lay(self.d)
        self.seal("nonos.img")
        with open(os.path.join(self.d, "nonos.img"), "ab") as f:
            f.write(b"x")
        self.assertEqual(self.check(), ["nonos.img: sha256 differs from IMAGE-SHA256SUMS",
                                        "nonos.img: blake3 differs from IMAGE-BLAKE3SUMS"])

    def test_an_image_without_its_sums_or_a_named_image_missing_fails(self):
        lay(self.d)
        self.seal("nonos.img")
        os.remove(os.path.join(self.d, rv.IMAGE_SUMS[1]))
        self.assertEqual(self.check(), ["IMAGE-BLAKE3SUMS: missing beside the image"])
        self.seal("nonos.img", "nonos.iso")
        os.remove(os.path.join(self.d, "nonos.iso"))
        self.assertEqual(self.check(), ["nonos.iso: named by the image sums, not a file in DIR"])

    def test_an_image_the_sums_leave_out_or_sums_that_disagree_fail(self):
        lay(self.d)
        self.seal("nonos.img")
        with open(os.path.join(self.d, "nonos.iso"), "wb") as f:
            f.write(b"iso")
        self.assertEqual(self.check(), ["nonos.iso: in DIR, not in IMAGE-SHA256SUMS"])
        os.remove(os.path.join(self.d, "nonos.iso"))
        with open(os.path.join(self.d, rv.IMAGE_SUMS[1]), "a") as f:
            f.write("0" * 64 + "  nonos.iso\n")
        self.assertIn("IMAGE-SHA256SUMS and IMAGE-BLAKE3SUMS name other files", self.check())

    def test_unsigned_sums_or_no_signers_file_fail(self):
        lay(self.d)
        self.seal("nonos.img", "nonos.iso")
        os.remove(os.path.join(self.d, rv.IMAGE_SIG))
        self.assertEqual(self.check(), ["IMAGE-SHA256SUMS.sig: missing beside the image sums"])
        self.sign()
        gone = os.path.join(self.d, "no-signers")
        self.assertEqual(self.check(gone), [f"{gone}: missing, so no key is named to sign the image"])

    def test_a_signature_left_without_its_sums_fails(self):
        lay(self.d)
        with open(os.path.join(self.d, rv.IMAGE_SIG), "w") as f:
            f.write("not a signature")
        self.assertEqual(self.check(), ["IMAGE-SHA256SUMS: missing beside the image",
                                        "IMAGE-BLAKE3SUMS: missing beside the image"])

    def test_another_key_namespace_or_changed_sums_are_refused(self):
        lay(self.d)
        self.seal("nonos.img", "nonos.iso")
        refused = [f"IMAGE-SHA256SUMS.sig: not a nonos-image signature over IMAGE-SHA256SUMS by a key of "
                   f"{self.key('allowed')}"]
        self.sign(key="other")
        self.assertEqual(self.check(), refused)
        self.sign(namespace="nonos-receipt")
        self.assertEqual(self.check(), refused)
        self.sign()
        self.assertEqual(self.check(self.signers(namespaces="git,nonos-receipt")), refused)
        # The same sums in another order: still true, not the bytes signed.
        sums = os.path.join(self.d, rv.IMAGE_SUMS[0])
        with open(sums) as f:
            lines = f.readlines()
        with open(sums, "w") as f:
            f.writelines(reversed(lines))
        self.assertEqual(self.check(), refused)


if __name__ == "__main__":
    unittest.main()
