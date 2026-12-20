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
"""Function spans over the shapes the tree writes: a trait declaration with
no body, a signature over several lines with an array type, braces inside
strings, characters and comments, a lifetime, and a nested function."""

import unittest

from . import functions

SOURCE = """\
pub trait Probe {
    fn id(&self) -> u32;
}
pub(crate) const fn width() -> [u8; 4]
{
    [0; 4]
}
unsafe extern "C" fn entry<'a>(x: &'a str) {
    let open = "{"; // a } in a comment
    let c = '{';
    fn inner() { }
}
"""


class Functions(unittest.TestCase):
    def test_spans(self):
        self.assertEqual(functions.spans(SOURCE), [
            ("width", 4, 7), ("entry", 8, 12), ("inner", 11, 11)])

    def test_dead_is_a_span_with_no_live_line(self):
        self.assertEqual(functions.dead(SOURCE, {9}), [("width", 4, 7), ("inner", 11, 11)])
        self.assertEqual(functions.dead(SOURCE, {11}), [("width", 4, 7)])
        self.assertEqual(functions.dead(SOURCE, set()), functions.spans(SOURCE))


if __name__ == "__main__":
    unittest.main()
