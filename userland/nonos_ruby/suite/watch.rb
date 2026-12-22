# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The watch on one case. The limit of a case is raised in it as an
# exception, which a test that defers interrupts never sees, nor a thread
# blocked in a call no signal ends. A case still running GRACE seconds
# (RUBY_TEST_GRACE_SECONDS) past its limit is recorded as a TIMEOUT, the
# place is moved past it and the process ends at once, so the next
# `ruby-test resume` goes on with the case after it.

module RubyTest
  module Watch
    GRACE = 30

    module_function

    def limit(c) = c.kind == :unit ? Unit.limit : BtestRun.limit(c)

    # What the block answers, unless the process ends first.
    def over(i, c, place, rec)
      after = limit(c) + RubyTest.whole(ENV["RUBY_TEST_GRACE_SECONDS"], GRACE)
      lock = Mutex.new
      done = false
      dog = Thread.new do
        sleep(after)
        lock.synchronize { stuck(i, c, place, rec, after) unless done }
      end
      yield
    ensure
      lock&.synchronize { done = true }
      dog&.kill
    end

    def stuck(i, c, place, rec, after)
      place.counts[:timeout] += 1
      place.mark(i + 1, "n")
      rec.record("TIMEOUT #{c.name} (still running #{after.round} seconds after it began)")
      Process.exit!(1)
    end
  end
end
