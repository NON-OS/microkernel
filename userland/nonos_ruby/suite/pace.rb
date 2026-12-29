# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The pace of the records on the serial console. The kernel echoes so many
# bytes of a program in each window of its own clock and drops the rest
# (src/syscall/microkernel/serial_share/quota.rs: SHARE bytes a WINDOW_MS),
# and a record that does not reach the console is a case the row reads as
# not run. The records spend at most BUDGET bytes in each window of this
# clock, less than half the share, so any window of the kernel, which
# meets at most two of these, holds under the share whatever the offset
# of the two clocks, with room left for what the cases print. A record
# that would go past the budget waits for the next window.

module RubyTest
  class Pace
    WINDOW_MS = 10_000
    BUDGET = 6 * 1024

    def initialize(now: -> { Process.clock_gettime(Process::CLOCK_MONOTONIC, :millisecond) },
                   sleep: ->(ms) { Kernel.sleep(ms / 1000.0) })
      @now = now
      @sleep = sleep
      @window = nil
      @spent = 0
    end

    # Wait, if need be, until `bytes` more fit the window, and count them.
    def take(bytes)
      roll
      if @spent.positive? && @spent + bytes > BUDGET
        @sleep.call((@window + 1) * WINDOW_MS - @now.call)
        roll
      end
      @spent += bytes
    end

    private

    def roll
      w = @now.call / WINDOW_MS
      return if w == @window
      @window = w
      @spent = 0
    end
  end
end
