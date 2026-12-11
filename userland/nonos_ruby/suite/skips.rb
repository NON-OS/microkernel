# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The bootstrap assertions the in-process runner does not run, each with
# its reason. Upstream runs every assertion in a ruby of its own; here they
# share one interpreter with the runner, so an assertion that needs its own
# process, acts on the process, or changes a class every case shares is
# skipped, never counted as a pass. The same assertions are skipped on Linux
# and on NONOS, so the two runs name the same cases.

module RubyTest
  module Skips
    CORE = %w[Object BasicObject Kernel Module Class Integer Float Numeric String
              Symbol Array Hash Range Proc Method UnboundMethod NilClass TrueClass
              FalseClass Comparable Enumerable Exception StandardError Struct
              Regexp Time Rational Complex Encoding IO File Dir Thread Fiber
              Process GC ObjectSpace Marshal Signal Ractor Warning RubyVM].join("|")

    RULES = [
      [/\bfork\b/, "forks a process"],
      [/\bexit!|\bexec\b/, "ends or replaces its process"],
      [/`|%x\W|\bsystem\b|\bspawn\b|\bpopen\b|Open3/, "starts a command"],
      [/\btrap\b|Process\.kill|\bkill\s*\(?\s*:/, "sends or traps a signal, which reaches the runner"],
      [/\bat_exit\b|\bEND\s*\{|define_finalizer/, "acts when its process exits"],
      [/\.reopen\b|\b(STDOUT|STDERR|\$stdout|\$stderr)\.close\b/, "reopens or closes a standard stream of the runner"],
      [/\bgets\b|\bSTDIN\b|\$stdin|\bARGF\b/, "reads the standard input, the console of the runner"],
      [/\bsetrlimit\b|Thread\.main\.(kill|raise|exit)/, "changes the process or its main thread"],
      [/^\s*(class|module)\s+(::)?(#{CORE})\b(?!\s*::)/,
       "changes a class of the core, which every case and the runner share"],
      [/\b(#{CORE})\.(class_eval|class_exec|module_eval|module_exec|prepend|include|send\s*\(?\s*:(define_method|remove_method|undef_method|alias_method))\b/,
       "changes a class of the core, which every case and the runner share"],
    ].freeze

    module_function

    def reason(kind, src, opts)
      return "checks how its process ends: the in-process runner gives it none" if kind == :normal_exit
      return "runs under the interpreter option #{opts[:opt]}" unless opts[:opt].to_s.empty?
      RULES.each { |re, why| return why if re.match?(src) }
      nil
    end
  end
end
