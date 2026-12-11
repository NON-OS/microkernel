# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The runner a test/unit TestCase reports to (TestCase#run in
# tool/lib/test/unit/testcase.rb calls options, info_signal, record and
# puke), keeping for one file how many tests passed, failed and were
# skipped. A pend or omit is a skip, and so is a test that loads a C
# extension of the test tree (-test-/...), which is not built in either run.

module RubyTest
  class Tally
    attr_reader :options, :lines, :report

    def initialize
      @options = { seed: 42 }
      @report = []
      @lines = []
      @counts = Hash.new(0)
      @first = {}
    end

    def info_signal = nil
    def start_time = nil
    def record(*) = nil

    def test(klass, name)
      @this = []
      klass.new(name.to_s).run(self)
      kind = (@this & %i[fail error]).first || @this.first || :pass
      @counts[kind] += 1
    end

    def puke(klass, name, e)
      kind, why = classify(e)
      @this << kind
      @first[kind] ||= "#{klass}##{name}: #{why}"
      @lines << "  #{kind} #{klass}##{name}: #{why}"
      kind.to_s[0].upcase
    end

    def classify(e)
      case e
      when Test::Unit::PendedError then [:skip, first_line(e.message)]
      when Test::Unit::AssertionFailedError then [:fail, first_line(e.message)]
      when LoadError
        return [:skip, "needs #{e.path}, a C extension of the test tree that is not built"] if e.path.to_s.start_with?("-test-/")
        [:error, "#{e.class}: #{first_line(e.message)}"]
      else [:error, "#{e.class}: #{first_line(e.message)}"]
      end
    end

    # [kind, why] of the whole file.
    def verdict
      run = @counts.values.sum
      bad = @counts[:fail] + @counts[:error]
      return [:fail, "#{bad} of #{run} tests failed, first #{@first[:fail] || @first[:error]}"] if bad.positive?
      return [:skip, "every test skipped, first #{@first[:skip]}"] if @counts[:pass].zero? && run.positive?
      return [:skip, "no test in the file"] if run.zero?
      [:pass, "#{@counts[:pass]} passed, #{@counts[:skip]} skipped"]
    end

    def first_line(text) = text.to_s.lines.first.to_s.chomp[0, 160]
  end
end
