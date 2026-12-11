# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Under the test/ruby files, every call that would start a process skips
# its test with the reason: a child ruby (EnvUtil.invoke_ruby, which
# assert_separately and assert_in_out_err use), fork, spawn, system,
# backquotes, exec and IO.popen. The same is done on Linux and on NONOS,
# so a test is skipped in both runs or in neither.

module RubyTest
  module NoProcess
    WHY = "starts a process, and the in-process runner starts none"

    def self.refuse(name)
      raise Test::Unit::PendedError, "#{name} #{WHY}"
    end

    module Calls
      %i[fork spawn system exec `].each do |m|
        define_method(m) { |*, **, &| NoProcess.refuse(m) }
        private m
      end
    end

    module Singleton
      %i[fork spawn exec popen invoke_ruby].each do |m|
        define_method(m) { |*, **, &| NoProcess.refuse(m) }
      end
    end

    def self.install
      Object.include(Calls)
      [Kernel, Process, IO, EnvUtil].each { |m| m.singleton_class.prepend(Singleton) }
    end
  end
end
