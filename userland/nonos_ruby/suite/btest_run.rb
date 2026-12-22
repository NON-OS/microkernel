# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# One bootstrap assertion run in this interpreter. The program is the one
# the upstream runner writes to a file (bootstraptest/runner.rb,
# make_srcfile): `print(begin; SRC; rescue BT_Skip; $!.message; end)`, under
# -W0, with the frozen_string_literal comment the assertion asks for. It is
# evaluated in an object of its own, so the methods and constants it
# defines stay with it, and what it prints is its result. An exit is the
# end of the program; an Interrupt or another signal ends the runner.

require "stringio"
require "timeout"
require_relative "sandbox"

class BT_Skip < Exception; end

module RubyTest
  module BtestRun
    # The time limit the upstream runner gives each assertion (BT.timeout).
    LIMIT = 180
    class TimedOut < Exception; end

    module_function

    def limit(c) = c.kind == :finish ? c.want.to_f : ((c.opts || {})[:timeout] || LIMIT).to_f

    # [kind, why]: kind is :pass, :fail or :timeout.
    def run(c)
      return [:fail, c.want.to_s] if c.kind == :flunk
      return syntax(c.src) if c.kind == :syntax
      limit = BtestRun.limit(c)
      out = Sandbox.around { output(c, limit) }
      return [:timeout, "not finished in #{limit.round} seconds"] if out.equal?(TimedOut)
      verdict(c, out)
    end

    def output(c, limit)
      out = StringIO.new
      saved = [$stdout, $VERBOSE]
      $stdout = out
      $VERBOSE = nil
      Timeout.timeout(limit, TimedOut) { evaluate(c) }
      out.string
    rescue TimedOut
      TimedOut
    rescue SignalException
      raise
    rescue SystemExit, Exception => e
      $stderr.puts("#{c.name}: #{e.class}: #{e.message.lines.first}") unless e.is_a?(SystemExit)
      out.string
    ensure
      $stdout, $VERBOSE = saved
    end

    def evaluate(c)
      box = Object.new
      def box.skip(msg) = raise(BT_Skip, msg.to_s)
      fsl = c.opts[:frozen_string_literal]
      code = +(fsl.nil? ? "" : "# frozen_string_literal: #{fsl}\n")
      code << "print(begin; #{c.src}; rescue BT_Skip; $!.message; end)\n"
      box.instance_eval(code, c.name.tr("/@", "._") + ".rb", 1)
    end

    def verdict(c, out)
      ok = case c.kind
           when :equal then c.want == out
           when :match then c.want.match?(out)
           when :not_match then !c.want.match?(out)
           else true
           end
      return [:pass, nil] if ok
      want = c.kind == :equal ? "expected #{c.want.inspect}" : "#{c.kind} #{c.want.inspect}"
      [:fail, "#{short(out.inspect)} (#{want})"]
    end

    # `ruby -c`: the program compiles.
    def syntax(src)
      RubyVM::InstructionSequence.compile(src)
      [:pass, nil]
    rescue SyntaxError => e
      [:fail, "not valid syntax: #{e.message.lines.first.to_s.chomp}"]
    end

    def short(text) = text.size > 120 ? "#{text[0, 117]}..." : text
  end
end
