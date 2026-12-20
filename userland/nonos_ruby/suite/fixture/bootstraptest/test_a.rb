# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Bootstrap assertions for the runner check (check.sh): a pass, a failure, a
# skip per reason, a timeout, two at one line, one ending the runner (a crash
# on the resume), one removing a core constant, one leaving a Ractor running.
assert_equal 'ok', %q{ :ok }
assert_equal '2', %q{ 1 + 2 }
assert_equal 'ok', %q{ fork { }; :ok }
assert_equal 'x', %q{ sleep }, timeout: 1
assert_normal_exit %q{ exit 1 }
assert_equal 'ok', %q{ :ok }, '', '--enable-frozen-string-literal'
assert_equal 'ok', %q{ class Integer; end; :ok }
assert_equal 'C', %q{ class C; end; C.name.split(':').last }
assert_equal 'C', %q{ class C; end; C.name.split(':').last }
assert_equal 'ok', %q{ $stdout.print "o"; "k" }
assert_equal 'ok', %q{ skip "ok" }
assert_equal 'true', %q{ "a".frozen? }, frozen_string_literal: true
assert_match(/\Aab+\z/, %q{ "abbb" })
assert_valid_syntax %q{ def m = 1 }
assert_finish 2, %q{ :done }
%w[a b].each { |x| assert_equal x, %Q{ "#{x}" } }
assert_equal 'ok', %q{ Dir.chdir("/"); ENV["RUBY_TEST_CHECK"] = "x"; :ok }
assert_equal 'ok', %q{ Dir.pwd == "/" || ENV.key?("RUBY_TEST_CHECK") ? :ng : :ok }
assert_equal '', %q{ raise SignalException, "TERM" }
assert_equal 'last', %q{ :last }
assert_equal 'nil', %q{ Object.__send__(:remove_const, :NilClass); nil.inspect }
assert_equal 'ok', %q{ Ractor.new { loop { sleep 0.01 } }; :ok }
