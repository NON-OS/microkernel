# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# A test/ruby file for the runner check (check.sh) that never ends, which
# the runner stops at its limit (RUBY_TEST_UNIT_SECONDS) as a timeout.
require 'test/unit'

class TestRunnerCheckD < Test::Unit::TestCase
  def test_hang = sleep
end
