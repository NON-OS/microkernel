# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The place of the run, kept in ROOT/elixir-test.at so a later
# `elixir-test resume` goes on from it: the index of a file, its state (r
# running, n next, d done) and the counts so far, as the place of
# erlang-test keeps it (userland/nonos_erlang/suite/erlang_test_place.erl).
# Every mark has the same width, so one write at the start of the file
# replaces the last. A run that reached its summary leaves
# ROOT/elixir-test.done, which keeps that SUMMARY line for a resume after
# it to say again.
defmodule ElixirTest.Place do
  alias ElixirTest.Records

  @kinds [:pass, :fail, :crash, :timeout, :skip]

  def new(root) do
    %{at: Path.join(root, "elixir-test.at"), done: Path.join(root, "elixir-test.done"),
      counts: Map.new(@kinds, &{&1, 0}), file: nil}
  end

  def done?(%{done: done}), do: File.regular?(done)

  # A new run: the done mark of an earlier one no longer holds.
  def clear_done(%{done: done}) do
    _ = File.rm(done)
    :ok
  end

  def open(%{at: at} = place) do
    case :file.open(at, [:read, :write, :raw, :binary]) do
      {:ok, f} -> {:ok, %{place | file: f}}
      error -> error
    end
  end

  def mark(%{file: f, counts: counts}, index, state) do
    line = :io_lib.format(~c"~6b ~s ~6b ~6b ~6b ~6b ~6b~n", [index, state | Enum.map(@kinds, &counts[&1])])

    case :file.pwrite(f, 0, line) do
      :ok -> :file.datasync(f)
      {:error, why} -> Records.record("MARK #{index} #{state} not written: #{inspect(why)}")
    end
  end

  def count(%{counts: counts} = place, kind), do: %{place | counts: Map.update!(counts, kind, &(&1 + 1))}

  def counted(%{counts: counts}, kind), do: Map.fetch!(counts, kind)

  # Where the last run left off: {the file to start from, the place}. A
  # file found running there ended the emulator or was stopped, and is
  # charged as a crash. No readable mark starts from the first file.
  def resume(%{at: at} = place, files) do
    total = tuple_size(files)

    with {:ok, text} <- File.read(at),
         [i, state | counts] when length(counts) == 5 <- String.split(text),
         [i | ns] <- Enum.map([i | counts], &whole/1),
         true <- is_integer(i) and i <= total and Enum.all?(ns, &is_integer/1) do
      from(i, state, %{place | counts: Map.new(Enum.zip(@kinds, ns))}, files, total)
    else
      _ -> {0, place}
    end
  end

  defp from(i, "d", place, _files, total) when i <= total, do: {total, place}
  defp from(i, _, place, _files, total) when i >= total, do: {total, place}
  defp from(i, "n", place, _files, _total), do: {i, place}

  defp from(i, "r", place, files, _total) do
    {name, _} = elem(files, i)
    Records.record("CRASH #{name} (it ended the emulator or was stopped)")
    {i + 1, count(place, :crash)}
  end

  defp from(_, _, place, _files, _total), do: {0, place}

  defp whole(text) do
    case Integer.parse(text) do
      {n, ""} when n >= 0 -> n
      _ -> :bad
    end
  end

  def write_done(%{done: done} = place, total, summary) do
    mark(place, total, "d")

    case File.write(done, summary <> "\n") do
      :ok -> :ok
      {:error, why} -> Records.record("DONE mark not written: #{inspect(why)}")
    end
  end

  # The SUMMARY line the done mark keeps, or, for a mark that keeps none,
  # that the run is complete.
  def kept_summary(%{done: done}) do
    kept =
      case File.read(done) do
        {:ok, text} -> text |> String.split("\n") |> hd()
        {:error, _} -> ""
      end

    if String.starts_with?(kept, "SUMMARY total ") do
      kept
    else
      "SUMMARY already complete in this boot"
    end
  end
end
