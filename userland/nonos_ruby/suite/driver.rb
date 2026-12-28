# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# ruby-test: the bootstrap tests and a list of test/ruby files of the
# pinned CRuby release, run in one interpreter, one case at a time
# (cases.txt). `ruby-test` starts from the first case, `ruby-test N` from
# case N (the counts are then of the cases from N on, the total still of
# the whole list), `ruby-test resume` from the place the last run left.
# Records: RUN N NAME, then PASS NAME, FAIL NAME (WHY) or TIMEOUT NAME (WHY),
# a case past its limit of 180 s (watch.rb); SKIP NAME: WHY for a case not
# run, never counted as a pass; CRASH NAME on a resume, for a case that ended
# the process or was stopped; BATCH where a batch stops; a final SUMMARY.
# The place lives in RUBY_TEST_ROOT (default /tmp), and runner.c starts this
# file in RUBY_TEST_ROOT/ruby-test, where the carried files are.

require_relative "records"
require_relative "place"
require_relative "cases"
require_relative "btest_run"
require_relative "unit"
require_relative "watch"

module RubyTest
  # A batch stops at a case boundary once it has run this long.
  BATCH_SECONDS = 120
  WORD = { pass: "PASS", fail: "FAIL", timeout: "TIMEOUT" }.freeze

  module_function

  def whole(text, otherwise)
    text.to_s.match?(/\A\d+\z/) ? text.to_i : otherwise
  end

  def now = Process.clock_gettime(Process::CLOCK_MONOTONIC).to_i

  def main(argv, root = ENV["RUBY_TEST_ROOT"].to_s)
    root = "/tmp" if root.empty?
    rec = Records.new
    begin
      cases = Cases.read(File.join(__dir__, "cases.txt"))
    rescue ScriptError, StandardError => e
      rec.record("ruby-test: the carried case list is not readable: #{e.message.lines.first.to_s.chomp}")
      return 2
    end
    place = Place.new(root, rec)
    from = start(argv, cases, place, rec)
    return from[0] if from.is_a?(Array)
    run(cases, from, place, rec, whole(ENV["RUBY_TEST_BATCH"], BATCH_SECONDS))
  end

  # The first case, or [status] when the run ends here.
  def start(argv, cases, place, rec)
    if argv == ["resume"]
      if place.done?
        # The summary the mark keeps, said again: the run that said it may
        # have ended past its share of the serial console.
        rec.record(place.kept_summary)
        return [0]
      end
      return place.resume(cases)
    end
    n = argv.empty? ? 0 : whole(argv[0], -1)
    # N one past the last case runs none and gives the summary: a new boot
    # starts there once the last case was begun and not ended.
    if argv.size > 1 || n.negative? || n > cases.size
      rec.record("ruby-test: usage: ruby-test [resume | N], N from 0 to #{cases.size}")
      return [2]
    end
    place.clear_done
    n
  rescue SystemCallError => e
    rec.record("ruby-test: could not clear the done mark: #{e.message}")
    [2]
  end

  def run(cases, from, place, rec, batch_seconds)
    begin
      place.open
    rescue SystemCallError => e
      rec.record("ruby-test: the place of the run cannot be kept in RUBY_TEST_ROOT (#{e.class})")
      return 2
    end
    batch = now
    (from...cases.size).each do |i|
      c = cases[i]
      if i > from && now - batch >= batch_seconds
        place.mark(i, "n")
        rec.record("BATCH stops before #{i} #{c.name}: run ruby-test resume")
        return 0
      end
      if c.skip
        place.counts[:skip] += 1
        rec.record("SKIP #{c.name}: #{c.skip}")
        next
      end
      rec.record("RUN #{i} #{c.name}")
      place.mark(i, "r")
      kind, why = Watch.over(i, c, place, rec) { one(c) }
      place.counts[kind] += 1
      rec.record(kind == :skip ? "SKIP #{c.name}: #{why}" : "#{WORD[kind]} #{c.name}#{why ? " (#{why})" : ""}")
      # A Ractor a case left running cannot be ended from here, and one
      # that spins starves every case after it in this interpreter, where
      # upstream gives each assertion a process of its own. The batch stops,
      # so the resume runs the rest in a fresh interpreter.
      if Ractor.count > 1 && i + 1 < cases.size
        place.mark(i + 1, "n")
        rec.record("BATCH stops before #{i + 1} #{cases[i + 1].name}: run ruby-test resume")
        return 0
      end
    end
    summary(cases, place, rec)
  end

  # A failure of the runner itself on a case fails that case alone.
  def one(c)
    c.kind == :unit ? Unit.run(c) : BtestRun.run(c)
  rescue ScriptError, StandardError => e
    [:fail, "the runner failed on it: #{e.class}: #{e.message.lines.first.to_s.chomp}"]
  end

  def summary(cases, place, rec)
    k = place.counts
    line = "SUMMARY total #{cases.size} pass #{k[:pass]} fail #{k[:fail]} crash #{k[:crash]} " \
           "timeout #{k[:timeout]} skip #{k[:skip]}"
    rec.record(line)
    place.write_done(cases.size, line)
    k[:fail] + k[:crash] + k[:timeout] == 0 ? 0 : 1
  end
end

exit(RubyTest.main(ARGV)) if $PROGRAM_NAME == __FILE__
