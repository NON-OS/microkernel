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
"""A small tree in the shape of the pinned release, for the tests of
select.py, wrap.py and pack.py: every directory of select.DIRS, the
testing library of testsuite/lib, and the tests of FILES."""

import os

from nonos_ocaml import select

FILES = {
    "basic/arrays.ml": "(* TEST *)\nlet () = print_endline \"a\"\n",
    "basic/arrays.reference": "a\n",
    "basic/flagged.ml": '(* TEST\n flags = "-unsafe";\n*)\nlet () = ()\n',
    "basic/expect.ml": "(* TEST\n expect;\n*)\nlet x = 1\n",
    "basic/helper.ml": "let helper = 1\n",
    "basic-more/tbuffer.ml": "(* TEST\n include testing;\n*)\nopen Testing;;\ntest true\n",
    "lib-sys/files.ml": "(* TEST *)\nlet c = open_in \"data\"\n",
    "lib-sys/opaque.ml": "(* TEST *)\nlet () = ()\n",
    "parallel/join.ml": "(* TEST *)\nlet () = Domain.join (Domain.spawn ignore)\n",
}


def tree(root):
    """Lay the tree out under ROOT; returns ROOT."""
    tests = os.path.join(root, "testsuite", "tests")
    for d in select.DIRS:
        os.makedirs(os.path.join(tests, d), exist_ok=True)
    os.makedirs(os.path.join(root, "testsuite", "lib"), exist_ok=True)
    with open(os.path.join(root, "testsuite", "lib", "testing.ml"), "w") as f:
        f.write("let test b = if not b then print_endline \"failed\"\nlet () = at_exit ignore\n")
    for name, text in FILES.items():
        with open(os.path.join(tests, name), "w") as f:
            f.write(text)
    return root
