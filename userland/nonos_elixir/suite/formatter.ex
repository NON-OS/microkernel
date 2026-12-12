# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The formatter of elixir-test, in the place of the CLI formatter of
# ExUnit: it prints nothing, and keeps the name of each test that fails or
# is invalid, and of each module whose setup_all fails, in a public table
# the runner reads once ExUnit.run has returned (ExUnit stops every
# formatter, and so drains its events, before it returns).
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
  def handle_cast({:test_finished, %ExUnit.Test{state: {kind, _}} = test}, n) when kind in [:failed, :invalid] do
    :ets.insert(@table, {{test.name, n}})
    {:noreply, n + 1}
  end

  def handle_cast({:module_finished, %ExUnit.TestModule{state: {:failed, _}} = m}, n) do
    :ets.insert(@table, {{"setup_all of #{inspect(m.name)}", n}})
    {:noreply, n + 1}
  end

  def handle_cast(_event, n), do: {:noreply, n}
end
