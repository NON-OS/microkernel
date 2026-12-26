# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The formatter of elixir-test, in the place of the CLI formatter of
# ExUnit: it keeps the name of each test that fails or is invalid, and of
# each module whose setup_all fails, in a public table the runner reads
# once ExUnit.run has returned (ExUnit stops every formatter, and so drains
# its events, before it returns). For a test that fails it records what
# ExUnit says of the failure, the assertion, its values and where, on WHY
# lines, so a failure on NONOS can be read from the serial log alone.
defmodule ElixirTest.Formatter do
  use GenServer

  @table :elixir_test_failed

  # Empties the table, made on the first call by the runner process,
  # which lives as long as the emulator.
  def clear() do
    if :ets.whereis(@table) == :undefined do
      :ets.new(@table, [:named_table, :public, :ordered_set])
    end

    :ets.delete_all_objects(@table)
  end

  def failed(), do: for({{n, _}} <- :ets.tab2list(@table), do: to_string(n))

  @impl true
  def init(_opts), do: {:ok, 0}

  @impl true
  def handle_cast({:test_finished, %ExUnit.Test{state: {kind, why}} = test}, n) when kind in [:failed, :invalid] do
    :ets.insert(@table, {{test.name, n}})
    if kind == :failed, do: say(test, why, n + 1)
    {:noreply, n + 1}
  end

  def handle_cast({:module_finished, %ExUnit.TestModule{state: {:failed, _}} = m}, n) do
    :ets.insert(@table, {{"setup_all of #{inspect(m.name)}", n}})
    {:noreply, n + 1}
  end

  def handle_cast(_event, n), do: {:noreply, n}

  # At most @lines lines of what ExUnit says of a failure, each a record.
  @lines 40
  defp say(test, failures, n) do
    test
    |> ExUnit.Formatter.format_test_failure(failures, n, 100, fn _, text -> text end)
    |> IO.iodata_to_binary()
    |> String.split("\n", trim: true)
    |> Enum.take(@lines)
    |> Enum.each(&ElixirTest.Records.record("WHY " <> ElixirTest.Records.line(&1)))
  end
end
