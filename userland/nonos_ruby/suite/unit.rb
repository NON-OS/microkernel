# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# One test/ruby file run in this interpreter by the test/unit of the tree
# (tool/lib/test/unit.rb), with its own automatic run at exit turned off:
# the file is loaded, then every test of each test class it made or added
# tests to runs. The case passes when no test failed and one at least
# passed; a file whose every test was skipped is skipped, with the first
# reason. Each test that failed or was skipped is printed on a line of its
# own, outside the records. A file not finished in LIMIT seconds
# (RUBY_TEST_UNIT_SECONDS) is a timeout: the limit is raised as an Interrupt,
# which test/unit lets through each test, as it lets a Ctrl-C through.

require "timeout"
require_relative "tally"

module RubyTest
  module Unit
    # The limit of one file, the one a bootstrap assertion has.
    LIMIT = 180
    # The search path of execvp in the C library when there is no PATH, as
    # the terminal of NONOS exports none: the helpers that look for a program
    # (EnvUtil.find_executable) split PATH and fail on its absence.
    DEFAULT_PATH = "/usr/local/bin:/bin:/usr/bin"
    class TimedOut < Interrupt; end
    @seen = []
    class << self
      attr_reader :seen
    end

    # Notes each test class that gains a test while a file loads.
    module Seen
      def method_added(name)
        super
        RubyTest::Unit.seen << self if name.to_s.start_with?("test")
      end
    end

    module_function

    def setup
      return if defined?(@ready)
      ENV["PATH"] ||= DEFAULT_PATH
      require "test/unit"
      # Files of the suite call Dir.mktmpdir without requiring tmpdir
      # (test_eval.rb, test_gced_eval_location), as test-all has it loaded by
      # a file before them in the same process. A round started by `resume`
      # is a new process, so the runner loads it, and a file passes or fails
      # the same in every round.
      require "tmpdir"
      Test::Unit::Runner.class_variable_set(:@@stop_auto_run, true)
      require_relative "no_process"
      NoProcess.install
      Test::Unit::TestCase.singleton_class.prepend(Seen)
      @ready = true
    end

    def limit = RubyTest.whole(ENV["RUBY_TEST_UNIT_SECONDS"], LIMIT)

    def run(c, limit = Unit.limit)
      setup
      tally = Tally.new
      Timeout.timeout(limit, TimedOut) { tests(c, tally) } || tally.verdict
    rescue TimedOut
      [:timeout, "not finished in #{limit} seconds"]
    ensure
      tally&.lines&.first(20)&.each { |l| puts l }
      puts "  and #{tally.lines.size - 20} more" if tally && tally.lines.size > 20
    end

    # nil once every test ran, else [kind, why].
    def tests(c, tally)
      before = Test::Unit::TestCase.test_suites
      seen.clear
      begin
        load File.expand_path(c.name)
      rescue ScriptError, StandardError => e
        return [:fail, "could not load: #{e.class}: #{e.message.lines.first.to_s.chomp}"]
      end
      classes(before).each { |k| k.test_methods.sort.each { |m| tally.test(k, m) } }
      nil
    end

    def classes(before)
      made = Test::Unit::TestCase.test_suites - before
      (made | seen.grep(Class)).select { |k| k < Test::Unit::TestCase }.sort_by(&:to_s)
    end
  end
end
