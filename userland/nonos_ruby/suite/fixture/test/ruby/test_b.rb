# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# A test/ruby file for the runner check (check.sh): one test passes, one
# fails, one is omitted and one forks, which the runner skips.
require 'test/unit'

class TestRunnerCheckB < Test::Unit::TestCase
  def test_pass = assert_equal(2, 1 + 1)
  def test_fail = assert_equal(3, 1 + 1)
  def test_omit = omit("not here")
  def test_fork = fork {}
end
