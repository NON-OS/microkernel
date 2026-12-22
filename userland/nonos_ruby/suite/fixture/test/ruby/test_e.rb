# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# A test/ruby file for the runner check (check.sh) that defers every
# interrupt, as a thread blocked in a call no signal ends would: the limit
# raised in it never lands, and the watch (watch.rb) ends the process.
require 'test/unit'

class TestRunnerCheckE < Test::Unit::TestCase
  def test_deaf = Thread.handle_interrupt(Object => :never) { sleep }
end
