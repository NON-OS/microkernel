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

"""Verified examples as token ids, with the loss on the answer alone."""

import json

# Positions the loss ignores.
IGNORE = -100


def load(path):
    """The messages of each example, in file order."""
    with open(path, encoding="utf-8") as f:
        return [json.loads(line)["messages"] for line in f if line.strip()]


def encode(tokenizer, messages, max_len):
    """The ids of the whole conversation and its labels: the ids of the answer,
    every other position ignored. None when the answer would not fit."""
    asked = tokenizer.apply_chat_template(messages[:-1], add_generation_prompt=True)
    whole = tokenizer.apply_chat_template(messages)
    if len(whole) > max_len or whole[: len(asked)] != asked:
        return None
    labels = [IGNORE] * len(asked) + whole[len(asked):]
    return whole, labels
