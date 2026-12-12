# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The records of the elixir-test runner, one line each, written to the
# device `user`, the standard output of the emulator, whatever group leader
# the run of a file set: what a test prints goes to a sink of its own
# (erlang_test_sink of userland/nonos_erlang/suite), so the records stand
# apart from it. Every record
# starts on a line of its own, as the records of the other runners do
# (userland/nonos_erlang/suite/erlang_test_records.erl).
defmodule ElixirTest.Records do
  def record(text), do: :io.put_chars(:user, ["\n", text, "\n"])

  def verdict(:pass, name, why), do: record("PASS #{name} (#{why})")
  def verdict(:fail, name, why), do: record("FAIL #{name} (#{line(why)})")
  def verdict(:timeout, name, why), do: record("TIMEOUT #{name} (#{line(why)})")

  # A reason on one line, at most 240 characters, with the work directory
  # named WORK, so a reason reads the same wherever the run is.
  def line(why) do
    text = if is_binary(why), do: why, else: inspect(why)
    work = Path.expand("../..")
    text |> String.replace(["\n", "\r"], " ") |> String.replace(work, "WORK") |> String.slice(0, 240)
  end
end
