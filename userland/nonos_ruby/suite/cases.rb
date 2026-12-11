# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The case list of the runner, from the carried cases.txt: each assertion of
# a bootstraptest file, then each test/ruby file. An assertion is named
# bootstraptest/FILE@LINE, with +2, +3 and on for a second and later one
# made at the same line; a file is named test/ruby/FILE. Any line the list
# does not know refuses the whole list.

require_relative "btest"
require_relative "skips"

module RubyTest
  Case = Struct.new(:name, :kind, :src, :want, :opts, :skip, keyword_init: true)

  module Cases
    module_function

    def read(list)
      cases = []
      File.readlines(list, chomp: true).each do |line|
        next if line.empty? || line.start_with?("#")
        kind, *files = line.split
        raise ArgumentError, "a line of #{list} names no file: #{line}" if files.empty?
        case kind
        when "btest" then files.each { |f| cases.concat(btest(f)) }
        when "unit" then files.each { |f| cases << Case.new(name: "test/ruby/#{f}", kind: :unit) }
        else raise ArgumentError, "#{list} has a line it does not know: #{line}"
        end
      end
      raise ArgumentError, "#{list} names no case" if cases.empty?
      cases
    end

    def btest(file)
      path = File.join("bootstraptest", file)
      seen = Hash.new(0)
      Btest.collect(path).map do |a|
        base = "#{path}@#{a.line}"
        n = (seen[base] += 1)
        name = n == 1 ? base : "#{base}+#{n}"
        Case.new(name: name, kind: a.kind, src: a.src, want: a.want, opts: a.opts,
                 skip: Skips.reason(a.kind, a.src, a.opts))
      end
    end
  end
end
