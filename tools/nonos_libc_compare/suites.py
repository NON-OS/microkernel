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
erlang-test (userland/nonos_erlang/suite/runner.c), elixir, whose program
is elixir-test (userland/nonos_elixir/suite/runner.c), r, whose program is
r-test (userland/nonos_r/suite/runner.c), swift, whose program is
swift-embedded-test (userland/nonos_swift/suite/runner.c), go, whose program is
go-std (userland/nonos_go/std/runner, one batch of the Go standard library
tests an image), haskell, whose program is haskell-test
(userland/nonos_haskell/suite/runner.c), cc, whose program
is cc-test (userland/nonos_llvm/cc/runner.c), and rustc, whose program is
rustc-test (userland/nonos_rustc/drive/runner.rs), from a step. cc and rustc
never resume: each start is a fresh run, so their boot is one round whose
line starts the runner. CPython regrtest keeps its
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
    fresh: bool = False


def runner(steps: str, program: str) -> Suite:
    """A runner that takes its step as its argument and resumes from its place."""
    return Suite(ROOT / steps, f"type:{program} resume", "run", lambda n: [f"type:{program} {n}"])


def fresh(steps: str, program: str) -> Suite:
    """A runner that takes its step as its argument and never resumes."""
    return Suite(ROOT / steps, f"type:{program}", "run", lambda n: [f"type:{program} {n}"], True)


SUITES = {
    "libc-test": runner("userland/nonos_musl/test/libc-test.steps", "libc-test"),
    "libcxx-test": runner("userland/nonos_libcxx/test/libcxx-test.steps", "libcxx-test"),
    "zig-std": runner("userland/nonos_zig/std/zig-std.steps", "zig-std"),
    "lua": runner("userland/nonos_lua/test/lua-test.steps", "lua-test"),
    "ruby": runner("userland/nonos_ruby/test/ruby-test.steps", "ruby-test"),
    "perl": runner("userland/nonos_perl/test/perl-test.steps", "perl-test"),
    "php": runner("userland/nonos_php/test/php-test.steps", "php-test"),
    "ocaml": runner("userland/nonos_ocaml/test/ocaml-test.steps", "ocaml-test"),
    "java": runner("userland/nonos_java/test/java-test.steps", "java-test"),
    "kotlin": runner("userland/nonos_kotlin/test/kotlin-test.steps", KOTLIN),
    "erlang": runner("userland/nonos_erlang/test/erlang-test.steps", "erlang-test"),
    "haskell": runner("userland/nonos_haskell/test/haskell-test.steps", "haskell-test"),
    "elixir": runner("userland/nonos_elixir/test/elixir-test.steps", "elixir-test"),
    "r": runner("userland/nonos_r/test/r-test.steps", "r-test"),
    "swift": runner("userland/nonos_swift/test/swift-embedded-test.steps", "swift-embedded-test"),
    "cc": fresh("userland/nonos_llvm/test/cc-test.steps", "cc-test"),
    "rustc": fresh("userland/nonos_rustc/test/rustc-test.steps", "rustc-test"),
    "go": runner("userland/nonos_go/test/go-std.steps", "go-std"),
    "regrtest": Suite(
        ROOT / "userland/nonos_cpython/test/regrtest.steps",
        "type:cpython /usr/lib/nonos_regrtest.py resume",
        "round",
        lambda n: [f"type:echo {n} n 0 0 0 0 0 > /tmp/regrtest.at", "key:ret", "wait:3",
                   "type:cpython /usr/lib/nonos_regrtest.py resume"],
    ),
}
