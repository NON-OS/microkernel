# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The records of the ruby-test runner, one line each, on a descriptor of
# their own: a case that redirects, reopens or closes the standard output
# does not take the verdicts with it. What the cases printed is flushed
# first and every record starts on a line of its own, as the records of the
# lua-test runner do (userland/nonos_lua/suite/records.h). They keep to the
# pace of the serial console (pace.rb), so none is dropped there.

require_relative "pace"

module RubyTest
  class Records
    def initialize(io = STDOUT, pace: Pace.new)
      @out = io.dup
      @out.sync = true
      @pace = pace
    end

    def record(line)
      [$stdout, $stderr, STDOUT, STDERR].uniq.each { |s| s.flush rescue nil }
      text = "\n#{line}\n"
      @pace.take(text.bytesize)
      @out.write(text)
    end
  end
end
