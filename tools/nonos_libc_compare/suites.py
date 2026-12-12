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
"""The suites that run in bounded boots (rounds.py): the steps file of a
whole run in one boot, the line that resumes the runner inside a boot,
the name its screenshots carry, and the lines that start it at a given
test on a new disk. libc-test and libcxx-test take the index as their
argument (userland/nonos_musl/test/runner.c, the runner of both), as do
zig-std (userland/nonos_zig/std/runner.zig), lua, whose program is
lua-test (userland/nonos_lua/suite/runner.c), ruby, whose program is
ruby-test (userland/nonos_ruby/suite/driver.rb), perl, whose program is
perl-test (userland/nonos_perl/suite/runner.c), php, whose program is
php-test (userland/nonos_php/suite/runner.c), ocaml, whose program is
ocaml-test (userland/nonos_ocaml/suite/runner.c), java, whose program is
java-test (userland/nonos_java/suite/JavaTest.java), kotlin, whose
program is KotlinTest (userland/nonos_kotlin/suite/KotlinTest.kt), which
java-test starts as `java-test kotlin`, erlang, whose program is
erlang-test (userland/nonos_erlang/suite/runner.c), and cc, whose program
is cc-test (userland/nonos_llvm/cc/runner.c), from a step. CPython regrtest keeps its
place in /tmp/regrtest.at (userland/nonos_cpython/nonos_regrtest.py), so a boot
writes that place, next test and no counts, then resumes from it."""

from pathlib import Path
from typing import Callable, NamedTuple

ROOT = Path(__file__).resolve().parents[2]
KOTLIN = "java-test kotlin"


class Suite(NamedTuple):
    steps: Path
    resume: str
    shot: str
    start: Callable[[int], list]


SUITES = {
    "libc-test": Suite(
        ROOT / "userland/nonos_musl/test/libc-test.steps",
        "type:libc-test resume",
        "run",
        lambda n: [f"type:libc-test {n}"],
    ),
    "libcxx-test": Suite(
        ROOT / "userland/nonos_libcxx/test/libcxx-test.steps",
        "type:libcxx-test resume",
        "run",
        lambda n: [f"type:libcxx-test {n}"],
    ),
    "zig-std": Suite(
        ROOT / "userland/nonos_zig/std/zig-std.steps",
        "type:zig-std resume",
        "run",
        lambda n: [f"type:zig-std {n}"],
    ),
    "lua": Suite(
        ROOT / "userland/nonos_lua/test/lua-test.steps",
        "type:lua-test resume",
        "run",
        lambda n: [f"type:lua-test {n}"],
    ),
    "ruby": Suite(
        ROOT / "userland/nonos_ruby/test/ruby-test.steps",
        "type:ruby-test resume",
        "run",
        lambda n: [f"type:ruby-test {n}"],
    ),
    "perl": Suite(
        ROOT / "userland/nonos_perl/test/perl-test.steps",
        "type:perl-test resume",
        "run",
        lambda n: [f"type:perl-test {n}"],
    ),
    "php": Suite(
        ROOT / "userland/nonos_php/test/php-test.steps",
        "type:php-test resume",
        "run",
        lambda n: [f"type:php-test {n}"],
    ),
    "ocaml": Suite(
        ROOT / "userland/nonos_ocaml/test/ocaml-test.steps",
        "type:ocaml-test resume",
        "run",
        lambda n: [f"type:ocaml-test {n}"],
    ),
    "java": Suite(
        ROOT / "userland/nonos_java/test/java-test.steps",
        "type:java-test resume",
        "run",
        lambda n: [f"type:java-test {n}"],
    ),
    "kotlin": Suite(
        ROOT / "userland/nonos_kotlin/test/kotlin-test.steps",
        f"type:{KOTLIN} resume",
        "run",
        lambda n: [f"type:{KOTLIN} {n}"],
    ),
    "erlang": Suite(
        ROOT / "userland/nonos_erlang/test/erlang-test.steps",
        "type:erlang-test resume",
        "run",
        lambda n: [f"type:erlang-test {n}"],
    ),
    "cc": Suite(
        ROOT / "userland/nonos_llvm/test/cc-test.steps",
        "type:cc-test resume",
        "run",
        lambda n: [f"type:cc-test {n}"],
    ),
    "regrtest": Suite(
        ROOT / "userland/nonos_cpython/test/regrtest.steps",
        "type:cpython /usr/lib/nonos_regrtest.py resume",
        "round",
        lambda n: [f"type:echo {n} n 0 0 0 0 0 > /tmp/regrtest.at", "key:ret", "wait:3",
                   "type:cpython /usr/lib/nonos_regrtest.py resume"],
    ),
}
