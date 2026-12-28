# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The place of the run, kept in ROOT/ruby-test.at so a later
# `ruby-test resume` goes on from it: the index of a case, its state (r
# running, n next, d done) and the counts so far. Every mark has the same
# width, so one write at the start of the file replaces the last. A run that
# reached its summary leaves ROOT/ruby-test.done.

module RubyTest
  KINDS = %i[pass fail crash timeout skip].freeze

  class Place
    attr_reader :counts

    def initialize(root, records)
      @at = File.join(root, "ruby-test.at")
      @done = File.join(root, "ruby-test.done")
      @records = records
      @counts = KINDS.to_h { |k| [k, 0] }
      @file = nil
    end

    def done?
      File.exist?(@done)
    end

    # A new run: the done mark of an earlier one no longer holds.
    def clear_done
      File.unlink(@done)
    rescue Errno::ENOENT
      nil
    end

    def open
      @file = File.open(@at, File::RDWR | File::CREAT, 0o644)
    end

    def mark(index, state)
      line = format("%6d %s %6d %6d %6d %6d %6d\n", index, state, *KINDS.map { |k| @counts[k] })
      @file.seek(0)
      @file.write(line)
      @file.flush
    rescue SystemCallError, IOError => e
      @records.record("MARK #{index} #{state} not written: #{e.message}")
    end

    # Where the last run left off: the case to start from. A case found
    # running there ended the process or was stopped, and is charged as a
    # crash. No readable mark starts from the first case.
    def resume(cases)
      fields = File.read(@at).split
      return 0 unless fields.size == 7 && fields[1].match?(/\A[rnd]\z/)
      at, state, *counts = fields
      return 0 unless (at + counts.join).match?(/\A\d+\z/) && at.to_i <= cases.size
      at = at.to_i
      KINDS.zip(counts) { |k, n| @counts[k] = n.to_i }
      return cases.size if state == "d" || at >= cases.size
      return at if state == "n"
      @counts[:crash] += 1
      @records.record("CRASH #{cases[at].name} (it ended the process or was stopped)")
      at + 1
    rescue SystemCallError
      0
    end

    def write_done(total, summary)
      mark(total, "d")
      File.write(@done, "#{summary}\n", perm: 0o644)
    rescue SystemCallError => e
      @records.record("DONE mark not written: #{e.message}")
    end

    # The SUMMARY line the done mark keeps, or, for a mark that keeps none,
    # that the run is complete.
    def kept_summary
      line = File.foreach(@done).first.to_s.chomp
      line.start_with?("SUMMARY total ") ? line : "SUMMARY already complete in this boot"
    rescue SystemCallError
      "SUMMARY already complete in this boot"
    end
  end
end
