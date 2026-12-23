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
"""The [store] go_std setting of nonos.toml: which batches of batches.txt
a development image carries, each a go-std program. One batch is the
integer K or the string "K"; several are a range "A-B" or a list [A, B].
Parsed here alone, at the seal, so every form fails the build with its
reason before any program is built."""


class SpecError(ValueError):
    pass


def _batch(value, count, form):
    if isinstance(value, bool) or not isinstance(value, int):
        raise SpecError(f"go_std = {form}: {value!r} is not a batch number")
    if not 1 <= value <= count:
        raise SpecError(f"go_std = {form}: batch {value} is not one of 1 to {count} in batches.txt")
    return value


def _number(text, form):
    if not text.isdigit():
        raise SpecError(f"go_std = {form}: {text!r} is not a batch number")
    return int(text)


def parse(value, count):
    """The batches value names, in ascending order, each once."""
    form = repr(value) if not isinstance(value, list) else str(value)
    if isinstance(value, str):
        first, dash, last = value.strip().partition("-")
        lo = _number(first.strip(), form)
        hi = _number(last.strip(), form) if dash else lo
        if hi < lo:
            raise SpecError(f"go_std = {form}: the range runs backwards")
        got = [_batch(k, count, form) for k in range(lo, hi + 1)]
    elif isinstance(value, list):
        got = [_batch(k, count, form) for k in value]
        if not got:
            raise SpecError(f"go_std = {form}: the list names no batch")
        if len(set(got)) != len(got):
            raise SpecError(f"go_std = {form}: a batch is named twice")
    else:
        got = [_batch(value, count, form)]
    return sorted(got)
