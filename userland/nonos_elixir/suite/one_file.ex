# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# One test file, run as `make test_stdlib` of the release runs it, in the
# same emulator as the files before it: Code.require_file compiles the file
# (whose first line requires test_helper.exs, the helper of the release,
# which starts ExUnit once with its exclusions), then ExUnit.run runs its
# tests with the exclusions of that helper and a location filter for each
# test the list leaves out, in the order they are defined (seed 0), every
# event to ElixirTest.Formatter. The whole runs in a process of its own
# whose group leader is a sink (erlang_test_sink of userland/nonos_erlang/
# suite), so what a test prints is not among the records. A file still
# running after its limit (ELIXIR_TEST_LIMIT seconds, default LIMIT, which
# a batch of the runner plus one file keeps inside a round of
# test/elixir-test.steps) is stopped and is a TIMEOUT; the working
# directory a file changes is put back after it.
defmodule ElixirTest.OneFile do
  @limit 180
  @dir "test/elixir"

  def run(name, parts) do
    limit = limit()
    {:ok, cwd} = File.cwd()
    ElixirTest.Formatter.clear()
    sink = :erlang_test_sink.start()

    {pid, ref} =
      spawn_monitor(fn ->
        Process.group_leader(self(), sink)
        exit({:elixir_test_done, steps(Path.join(@dir, name), parts)})
      end)

    result =
      receive do
        {:DOWN, ^ref, :process, ^pid, {:elixir_test_done, r}} -> r
        {:DOWN, ^ref, :process, ^pid, other} -> {:fail, "the run of the file ended: #{inspect(other)}"}
      after
        limit * 1000 ->
          Process.exit(pid, :kill)
          receive do: ({:DOWN, ^ref, :process, ^pid, _} -> :ok)
          {:timeout, "still running after #{limit} s"}
      end

    :erlang_test_sink.stop(sink)
    :ok = File.cd(cwd)
    result
  end

  defp limit() do
    case Integer.parse(System.get_env("ELIXIR_TEST_LIMIT", "")) do
      {n, ""} when n > 0 -> n
      _ -> @limit
    end
  end

  defp steps(path, parts) do
    _ = Application.load(:ex_unit)
    Application.put_env(:ex_unit, :autorun, false)

    try do
      Code.require_file(path)
    rescue
      e -> {:fail, "the file does not compile: " <> Exception.message(e)}
    catch
      kind, why -> {:fail, "the file does not load: #{inspect({kind, why})}"}
    else
      _ -> tests(path, parts)
    end
  end

  defp tests(path, parts) do
    exclude = helper_exclusions() ++ Enum.map(parts, &{:location, {path, &1}})
    ExUnit.configure(exclude: exclude, formatters: [ElixirTest.Formatter], seed: 0, autorun: false)
    %{total: total, failures: failures, excluded: excluded, skipped: skipped} = ExUnit.run()

    case ElixirTest.Formatter.failed() do
      [] when failures == 0 -> {:pass, "#{total} tests, #{excluded} excluded, #{skipped} skipped"}
      failed -> {:fail, "#{failures} of #{total} tests failed: " <> Enum.join(failed, "; ")}
    end
  end

  # The exclusions test_helper.exs gave ExUnit.start, read before the
  # first file adds its own.
  defp helper_exclusions() do
    case :persistent_term.get({__MODULE__, :exclude}, nil) do
      nil ->
        exclude = Keyword.get(ExUnit.configuration(), :exclude, [])
        :persistent_term.put({__MODULE__, :exclude}, exclude)
        exclude

      exclude ->
        exclude
    end
  end
end
