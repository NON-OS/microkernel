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

"""The loss falls on the answer alone, and an answer that would not fit, or a
template that does not begin the whole with the question, is left out."""

import json
import os
import tempfile
import unittest

from .examples import IGNORE, encode, load


class Template:
    """A tokenizer whose template is one id per message, then 9 to begin an answer."""

    def apply_chat_template(self, messages, add_generation_prompt=False):
        ids = []
        for m in messages:
            ids += [1 if m["role"] == "user" else 2] + [ord(c) for c in m["content"]]
        return ids + ([9] if add_generation_prompt else [])


ASKED = [{"role": "user", "content": "ab"}]
WHOLE = ASKED + [{"role": "assistant", "content": "xy"}]


class Encode(unittest.TestCase):
    def test_only_the_answer_is_learned(self):
        tok = Template()
        # The template begins an answer with the id of the assistant, not 9: a
        # mismatch is refused rather than mislabelled.
        self.assertIsNone(encode(tok, WHOLE, 100))

    def test_labels_cover_the_answer(self):
        class Matching(Template):
            def apply_chat_template(self, messages, add_generation_prompt=False):
                ids = super().apply_chat_template(messages)
                return ids + [2] if add_generation_prompt else ids

        ids, labels = encode(Matching(), WHOLE, 100)
        self.assertEqual(ids, [1, 97, 98, 2, 120, 121])
        self.assertEqual(labels, [IGNORE, IGNORE, IGNORE, IGNORE, 120, 121])
        self.assertIsNone(encode(Matching(), WHOLE, 5))

    def test_load_reads_each_line(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "ex.jsonl")
            with open(path, "w", encoding="utf-8") as f:
                f.write(json.dumps({"messages": WHOLE}) + "\n\n" + json.dumps({"messages": ASKED}) + "\n")
            self.assertEqual(load(path), [WHOLE, ASKED])


if __name__ == "__main__":
    unittest.main()
