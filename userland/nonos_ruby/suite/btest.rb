# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The assertions of one bootstraptest file, collected as the upstream
# runner (bootstraptest/runner.rb) collects them: the file is run with the
# same assertion methods, each of which only records what it would check.
# The upstream runner starts a ruby for every assertion; this runner has no
# process to start, so driver.rb runs each in the running interpreter
# (btest_run.rb).

module RubyTest
  module Btest
    Assertion = Struct.new(:kind, :src, :want, :opts, :line)

    # The methods a bootstraptest file calls, on an object of its own, so a
    # helper the file defines stays with that file.
    class Collector
      attr_reader :list

      def initialize(path)
        @path = path
        @list = []
      end

      def assert_equal(expected, src, _message = "", opt = "", **kw) = add(:equal, src, expected, opt, kw)
      def assert_match(pattern, src, _message = "", **kw) = add(:match, src, pattern, "", kw)
      def assert_not_match(pattern, src, _message = "") = add(:not_match, src, pattern, "", {})
      def assert_valid_syntax(src, _message = "") = add(:syntax, src, nil, "", {})
      def assert_normal_exit(src, *_rest, **_kw) = add(:normal_exit, src, nil, "", {})
      def assert_finish(seconds, src, _message = "") = add(:finish, src, seconds, "", {})
      def flunk(message = "") = add(:flunk, "", message, "", {})
      def show_limit(*, **) = nil
      def target_platform = RUBY_PLATFORM
      def yjit_enabled? = false
      def zjit_enabled? = false

      private

      # The line is the innermost one in the file: an assertion made by a
      # helper the file defines is named where the helper makes it.
      def add(kind, src, want, opt, kw)
        loc = caller_locations.find { |l| l.path == @path }
        opts = { opt: opt.to_s }.merge(kw)
        @list << Assertion.new(kind, src.to_s, want, opts, loc ? loc.lineno : 0)
        nil
      end
    end

    def self.collect(path)
      c = Collector.new(path)
      c.instance_eval(File.read(path), path, 1)
      c.list
    end
  end
end
