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

"""The image leaves out what the device refuses as the NONOS image's own
files (image_carried.py, capsule_linux member/image.rs), and keeps a program
among them under the box, where only the image's own run meets it: the rest
of a package's bytes stay in their order, and a package with none is its own
tar, byte for byte."""

import io
import tarfile
import unittest

from nonos_market_catalogue.tarwalk import walk

from . import image_carried, image_split

IMAGE = ["/etc/ssl/cert.pem", "/usr/bin/make", "/usr/bin/python3", "/usr/bin/sqlite3"]


def tar(items, fmt=tarfile.USTAR_FORMAT) -> bytes:
    """A tar of (name, kind, body or link target), as Alpine packs one."""
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w", format=fmt) as t:
        for name, kind, value in items:
            info = tarfile.TarInfo(name)
            info.mtime, info.mode = 0, 0o755
            if kind == "file":
                info.size = len(value)
                t.addfile(info, io.BytesIO(value))
                continue
            info.type = {"dir": tarfile.DIRTYPE, "symlink": tarfile.SYMTYPE, "hardlink": tarfile.LNKTYPE}[kind]
            info.linkname = value or ""
            t.addfile(info)
    return buf.getvalue()


def target(data: bytes, name: str) -> tuple:
    """The kind and link target of the entry `name`."""
    with tarfile.open(fileobj=io.BytesIO(data)) as t:
        m = t.getmember(name)
    return ("symlink" if m.issym() else "hardlink" if m.islnk() else "other", m.linkname)


def names(data: bytes) -> list:
    return [e.name.decode() for e in walk(data)]


class Carried(unittest.TestCase):
    def test_the_list_is_the_store_catalogues_linux_group_from_the_root(self):
        files = image_carried.carried()
        self.assertIn("/usr/bin/python3", files)
        self.assertIn("/etc/ssl/cert.pem", files)
        self.assertEqual(files, sorted(set(files)))
        self.assertTrue(all(f.startswith("/") and not f.startswith("/linux/") for f in files))

    def test_a_file_the_image_carries_is_left_out_and_the_rest_kept_in_order(self):
        ssl = tar([(".PKGINFO", "file", b"pkgname = ca-certificates\n"),
                   ("etc/ssl/", "dir", None),
                   ("etc/ssl/cert.pem", "file", b"PEM"),
                   ("etc/ssl/certs/ca.pem", "file", b"CA")])
        out, gone, boxed = image_carried.without("ca-certificates", ssl, IMAGE)
        self.assertEqual((gone, boxed), (["/etc/ssl/cert.pem"], []))
        self.assertEqual(names(out), [".PKGINFO", "etc/ssl", "etc/ssl/certs/ca.pem"])
        kept = [e for e in image_split.entries(ssl) if b"etc/ssl/cert.pem\0" not in e[:100]]
        self.assertEqual(out, b"".join(kept) + image_split.END, "the package's own bytes, one entry fewer")
        self.assertEqual(len(out) % 512, 0)

    def test_python3_s_link_is_kept_under_the_box_naming_its_target_from_the_root(self):
        python3 = tar([(".PKGINFO", "file", b"pkgname = python3\n"),
                       ("usr/bin/", "dir", None),
                       ("usr/bin/python3", "symlink", "python3.14"),
                       ("usr/bin/python3.14", "file", b"\x7fELF python"),
                       ("usr/lib/libpython3.14.so.1.0", "file", b"\x7fELF lib")])
        out, gone, boxed = image_carried.without("python3", python3, IMAGE)
        self.assertEqual((gone, boxed), ([], ["/usr/bin/python3"]))
        self.assertEqual(names(out), [".PKGINFO", "usr/bin", "usr/lib/nonos-box/usr/bin/python3",
                                      "usr/bin/python3.14", "usr/lib/libpython3.14.so.1.0"])
        self.assertEqual(target(out, "usr/lib/nonos-box/usr/bin/python3"), ("symlink", "/usr/bin/python3.14"))
        self.assertEqual(len(out) % 512, 0)

    def test_make_and_pip_make_s_file_kept_under_the_box_pip_where_it_is(self):
        data = tar([("usr/bin/make", "file", b"\x7fELF make"),
                    ("usr/bin/pip", "file", b"#!/usr/bin/python3\n"),
                    ("usr/bin/pip3", "file", b"#!/usr/bin/python3\n")])
        out, gone, boxed = image_carried.without("make", data, IMAGE)
        self.assertEqual((gone, boxed), ([], ["/usr/bin/make"]))
        got = {e.name: (e.kind, e.body) for e in walk(out)}
        self.assertEqual(got[b"usr/lib/nonos-box/usr/bin/make"], ("file", b"\x7fELF make"))
        self.assertEqual(got[b"usr/bin/pip"], ("file", b"#!/usr/bin/python3\n"))
        self.assertEqual(got[b"usr/bin/pip3"], ("file", b"#!/usr/bin/python3\n"))
        self.assertNotIn(b"usr/bin/make", got, "the NONOS image's make keeps its path")
        with tarfile.open(fileobj=io.BytesIO(out)) as t:
            made = [m for m in t.getmembers() if m.name == "usr/lib/nonos-box/usr/bin/make"][0]
        self.assertEqual(made.mode & 0o111, 0o111, "still a program")

    def test_only_a_program_straight_in_a_bin_directory_is_kept(self):
        self.assertTrue(image_carried.program("/usr/bin/python3"))
        self.assertTrue(image_carried.program("/sbin/route"))
        for at in ["/etc/ssl/cert.pem", "/usr/bin/", "/usr/bin/sub/x", "/usr/lib/python3"]:
            self.assertFalse(image_carried.program(at), at)

    def test_a_package_with_none_of_them_is_its_own_tar(self):
        other = tar([("usr/bin/python3.12", "file", b"x"), ("usr/share/doc/sqlite3", "file", b"y")])
        self.assertEqual(image_carried.without("other", other, IMAGE), (other, [], []))

    def test_a_link_at_a_directory_above_one_is_left_out_but_a_directory_is_not(self):
        linked = tar([("etc/ssl", "symlink", "../usr/share/ssl"), ("usr/bin/", "dir", None)])
        out, gone, boxed = image_carried.without("ssl", linked, IMAGE)
        self.assertEqual((gone, boxed), (["/etc/ssl"], []))
        self.assertEqual(names(out), ["usr/bin"])

    def test_a_long_name_goes_with_the_record_before_it(self):
        long = "usr/share/" + "d" * 120 + "/x"
        image = IMAGE + ["/" + long]
        data = tar([(long, "file", b"long"), ("usr/bin/env", "file", b"env")], fmt=tarfile.PAX_FORMAT)
        out, gone, boxed = image_carried.without("long", data, sorted(image))
        self.assertEqual((gone, boxed), (["/" + long], []))
        self.assertEqual(names(out), ["usr/bin/env"])
        self.assertNotIn(b"d" * 120, out, "no pax record is left without its entry")

    def test_a_hard_link_kept_to_an_entry_left_out_is_refused(self):
        data = tar([("etc/ssl/cert.pem", "file", b"PEM"), ("etc/ssl/again.pem", "hardlink", "etc/ssl/cert.pem")])
        with self.assertRaises(ValueError):
            image_carried.without("ssl", data, IMAGE)

    def test_a_hard_link_to_a_program_kept_under_the_box_names_it_there(self):
        data = tar([("usr/bin/sqlite3", "file", b"db"), ("usr/bin/sqlite3-again", "hardlink", "usr/bin/sqlite3")])
        out, gone, boxed = image_carried.without("sqlite", data, IMAGE)
        self.assertEqual((gone, boxed), ([], ["/usr/bin/sqlite3"]))
        self.assertEqual(target(out, "usr/bin/sqlite3-again"), ("hardlink", "usr/lib/nonos-box/usr/bin/sqlite3"))

if __name__ == "__main__":
    unittest.main()
