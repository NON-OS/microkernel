# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# What one bootstrap assertion may change that the next would see, put
# back after it: the threads it started (killed), the working directory,
# the environment, the load path and the features it unloaded, the global
# separators, the collector stress, the default encodings, how threads
# report and abort, and the constants of Object it removed (bootstraptest/
# test_class.rb removes TrueClass, FalseClass and NilClass, which the
# test/unit of the tree needs when it loads).

module RubyTest
  module Sandbox
    GLOBALS = %i[$, $/ $; $\\ $stderr].freeze

    module_function

    def around
      threads = Thread.list
      dir = Dir.pwd
      env = ENV.to_h
      load = [$LOAD_PATH.dup, $LOADED_FEATURES.dup]
      globals = GLOBALS.map { |g| eval(g.to_s) }
      enc = [Encoding.default_external, Encoding.default_internal]
      report = Thread.report_on_exception
      consts = constants
      yield
    ensure
      (Thread.list - threads).each do |t|
        t.kill
        t.join(1)
      end
      Dir.chdir(dir) if Dir.pwd != dir
      ENV.replace(env) if ENV.to_h != env
      $LOAD_PATH.replace(load[0])
      $LOADED_FEATURES.concat(load[1] - $LOADED_FEATURES)
      GLOBALS.zip(globals) { |g, v| restore(g, v) }
      GC.stress = false
      Thread.abort_on_exception = false
      Thread.report_on_exception = report
      Encoding.default_external, Encoding.default_internal = enc
      put_back(consts) if consts
    end

    # The constants of Object with their values, but those still to be
    # autoloaded, which reading would load.
    def constants
      verbose = $VERBOSE
      $VERBOSE = nil
      Object.constants.reject { |n| Object.autoload?(n) }.to_h { |n| [n, Object.const_get(n)] }
    ensure
      $VERBOSE = verbose
    end

    def put_back(consts)
      (consts.keys - Object.constants).each { |n| Object.const_set(n, consts[n]) }
    end

    def restore(name, value)
      case name
      when :$, then $, = value
      when :$/ then $/ = value
      when :$; then $; = value
      when :"$\\" then $\ = value
      when :$stderr then $stderr = value
      end
    end
  end
end
