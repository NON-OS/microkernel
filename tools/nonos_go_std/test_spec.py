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
import unittest

from nonos_go_std.spec import SpecError, parse


class Forms(unittest.TestCase):
    def test_one_integer_is_one_batch(self):
        self.assertEqual(parse(3, 10), [3])

    def test_one_number_in_a_string_is_one_batch(self):
        self.assertEqual(parse("3", 10), [3])

    def test_a_range_names_each_batch_from_first_to_last(self):
        self.assertEqual(parse("5-10", 10), [5, 6, 7, 8, 9, 10])

    def test_a_list_comes_back_in_ascending_order(self):
        self.assertEqual(parse([7, 5, 6], 10), [5, 6, 7])


class Refusals(unittest.TestCase):
    def refused(self, value, why, count=10):
        with self.assertRaises(SpecError) as e:
            parse(value, count)
        self.assertIn(why, str(e.exception))

    def test_a_batch_past_batches_txt_is_refused(self):
        self.refused(11, "batch 11 is not one of 1 to 10")

    def test_batch_zero_is_refused(self):
        self.refused(0, "batch 0 is not one of 1 to 10")

    def test_a_range_ending_past_batches_txt_is_refused(self):
        self.refused("9-11", "batch 11 is not one of 1 to 10")

    def test_a_backwards_range_is_refused(self):
        self.refused("6-5", "the range runs backwards")

    def test_an_empty_list_is_refused(self):
        self.refused([], "the list names no batch")

    def test_a_batch_named_twice_is_refused(self):
        self.refused([5, 6, 5], "a batch is named twice")

    def test_a_bool_is_not_a_batch(self):
        self.refused(True, "is not a batch number")

    def test_a_word_is_not_a_batch(self):
        self.refused("five", "is not a batch number")

    def test_a_negative_number_is_not_a_batch(self):
        self.refused("-3", "is not a batch number")

    def test_a_string_in_a_list_is_not_a_batch(self):
        self.refused([5, "6"], "is not a batch number")


if __name__ == "__main__":
    unittest.main()
