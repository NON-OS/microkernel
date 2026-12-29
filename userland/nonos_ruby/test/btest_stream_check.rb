# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# btest_run.rb on this host: a case runs with a $stderr of its own, not the
# stream Ruby started with, so a syntax error it reads is not coloured for
# the Terminal its runner writes to (bootstraptest/test_literal_suffix.rb
# and test_syntax.rb read the reason out of the message); what it wrote
# there reaches the runner errors after it, and the streams are back.
#   ruby userland/nonos_ruby/test/btest_stream_check.rb

require "stringio"
require_relative "../suite/btest_run"

Case = Struct.new(:kind, :src, :want, :opts, :name)

def fail!(why)
  warn("btest stream check: #{why}")
  exit(1)
end

def run(src, want)
  RubyTest::BtestRun.run(Case.new(:equal, src, want, {}, "check@1"))
end

caught = StringIO.new
saved = $stderr
$stderr = caught
$runner_errors = caught
begin
  own = run("$stderr.equal?(STDERR) || $stderr.equal?($runner_errors)", "false")
  said = run("$stderr.print('to the runner'); 1", "1")
  reason = run(%q{begin eval('1ir', nil, '', 0); rescue SyntaxError => e; e.message[/(?:\^~*|\A:(?:\d+:)? syntax error,) (.*)/, 1]; end},
               "unexpected local variable or method, expecting end-of-input")
ensure
  $stderr = saved
end
fail!("the case wrote to the stream of the runner: #{own.inspect}") unless own == [:pass, nil]
fail!("what the case wrote did not follow: #{caught.string.inspect}") unless caught.string == "to the runner"
fail!("the stream was not given back") unless $stderr.equal?(saved)
fail!("the reason of a syntax error: #{reason.inspect}") unless reason == [:pass, nil]
puts("btest stream check: ok")
