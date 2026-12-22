# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# A test/ruby file for the runner check (check.sh), which runs it with no
# PATH: two tests pass, one of them finding the PATH the runner gives, and
# one asks for a ruby of its own, which the runner skips; the file passes.
require 'test/unit'

class TestRunnerCheckC < Test::Unit::TestCase
  def test_pass = assert_match(/b/, "abc")
  def test_child = assert_separately([], "p 1")
  def test_path = assert_equal("/usr/local/bin:/bin:/usr/bin", ENV["PATH"])
end
