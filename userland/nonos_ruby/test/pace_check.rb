# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# pace.rb on this host, with a clock it is handed: the records of a long
# run, written as fast as they come, put no more than the share of the
# serial console (16 KiB, src/syscall/microkernel/serial_share/quota.rs)
# into any window of the kernel, whatever the offset of its clock, and a
# record is held only when the window it would go in is spent.
#   ruby userland/nonos_ruby/test/pace_check.rb

require_relative "../suite/pace"

SHARE = 16 * 1024
KERNEL_WINDOW_MS = 10_000

def fail!(why)
  warn("pace check: #{why}")
  exit(1)
end

clock = 1_234_567
sent = []
pace = RubyTest::Pace.new(now: -> { clock }, sleep: ->(ms) { fail!("a wait of #{ms} ms") if ms <= 0 || ms > 10_000; clock += ms })
# 5000 records of 40 to 140 bytes, 1 ms apart: far past the share a window.
5000.times do |i|
  n = 40 + (i * 37) % 101
  pace.take(n)
  sent << [clock, n]
  clock += 1
end
(0...KERNEL_WINDOW_MS).step(125) do |offset|
  per = Hash.new(0)
  sent.each { |t, n| per[(t + offset) / KERNEL_WINDOW_MS] += n }
  worst = per.values.max
  fail!("#{worst} bytes in a window of the kernel at offset #{offset} ms") if worst > SHARE
end
own = Hash.new(0)
sent.each { |t, n| own[t / RubyTest::Pace::WINDOW_MS] += n }
fail!("a window over its budget") if own.values.max > RubyTest::Pace::BUDGET
# A slow run is never held: 1 record a second, each in budget.
clock = 0
held = false
slow = RubyTest::Pace.new(now: -> { clock }, sleep: ->(_) { held = true })
100.times { slow.take(100); clock += 1000 }
fail!("a slow run was held") if held
# A record larger than the budget alone still goes, in a window of its own.
clock = 5
big = RubyTest::Pace.new(now: -> { clock }, sleep: ->(ms) { clock += ms })
big.take(100)
big.take(RubyTest::Pace::BUDGET + 1)
fail!("a large record did not wait for the next window") unless clock >= 10_000
puts "pace check: #{sent.size} records within the share at every offset"
