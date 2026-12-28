# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# elixir-test: the ExUnit test files of lib/elixir/test/elixir of the
# pinned Elixir release, one file at a time, in this emulator (files.txt).
# `elixir-test` starts from the first file, `elixir-test N` from file N
# (the counts are then of the files from N on, the total still of the whole
# list), `elixir-test resume` from the place the last run left. Records:
# RUN N NAME, then PASS NAME (...) or FAIL NAME (...) with the counts of
# ExUnit for the file, TIMEOUT NAME (WHY) for a file past its limit, SKIP
# NAME: WHY for a file the list leaves out; CRASH NAME on a resume, for a
# file that ended the emulator or was stopped; BATCH where a batch stops;
# and a final SUMMARY. runner.c starts this module in ELIXIR_TEST_ROOT/
# elixir-test (default /tmp/elixir-test), where the carried files are; they
# run from its lib/elixir, as `make test_stdlib` of the release runs them.
defmodule :elixir_test do
  alias ElixirTest.{Files, OneFile, Place, Records}

  # A batch stops at a file boundary once it has run this long.
  @batch_seconds 240

  # -run elixir_test main gives no list when no argument follows.
  def main(), do: main([])

  def main(args), do: :erlang.halt(status(Enum.map(args, &List.to_string/1)), flush: true)

  defp status(args) do
    {:ok, _} = Application.ensure_all_started(:elixir)
    _ = Application.start(:logger)
    place = Place.new(root())

    case Files.read("files.txt") do
      {:ok, files} ->
        :ok = File.cd("lib/elixir")

        case start(args, files, place) do
          {:stop, status} -> status
          {from, place} -> run(files, from, place, whole(System.get_env("ELIXIR_TEST_BATCH", ""), @batch_seconds))
        end

      {:error, why} ->
        Records.record("elixir-test: the carried file list is not readable: #{why}")
        2
    end
  end

  defp root(), do: System.get_env("ELIXIR_TEST_ROOT", "") |> then(&if(&1 == "", do: "/tmp", else: &1))

  defp whole(text, otherwise) do
    case Integer.parse(text) do
      {n, ""} when n >= 0 -> n
      _ -> otherwise
    end
  end

  # The first file and the place, or {:stop, status} when the run ends here.
  defp start(["resume"], files, place) do
    if Place.done?(place) do
      # The summary the mark keeps, said again: the run that said it may
      # have ended past its share of the serial console.
      Records.record(Place.kept_summary(place))
      {:stop, 0}
    else
      Place.resume(place, files)
    end
  end

  defp start(args, files, place) do
    n = if args == [], do: 0, else: whole(Enum.join(args, " "), -1)

    # N one past the last file runs none and gives the summary.
    if n >= 0 and n <= tuple_size(files) do
      Place.clear_done(place)
      {n, place}
    else
      Records.record("elixir-test: usage: elixir-test [resume | N], N from 0 to #{tuple_size(files)}")
      {:stop, 2}
    end
  end

  defp run(files, from, place, limit) do
    case Place.open(place) do
      {:ok, open} ->
        loop(files, from, from, open, now(), limit)

      {:error, why} ->
        Records.record("elixir-test: the place of the run cannot be kept: #{inspect(why)}")
        2
    end
  end

  defp loop(files, i, _from, place, _batch, _limit) when i >= tuple_size(files), do: summary(files, place)

  defp loop(files, i, from, place, batch, limit) do
    {name, list} = elem(files, i)

    cond do
      i > from and now() - batch >= limit ->
        Place.mark(place, i, "n")
        Records.record("BATCH stops before #{i} #{name}: run elixir-test resume")
        0

      match?({:skip, _}, list) ->
        Records.record("SKIP #{name}: #{elem(list, 1)}")
        loop(files, i + 1, from, Place.count(place, :skip), batch, limit)

      true ->
        Records.record("RUN #{i} #{name}")
        Place.mark(place, i, "r")
        {kind, why} = OneFile.run(name, elem(list, 1))
        place = Place.count(place, kind)
        Place.mark(place, i + 1, "n")
        Records.verdict(kind, name, why)
        if kind == :timeout, do: 1, else: loop(files, i + 1, from, place, batch, limit)
    end
  end

  defp summary(files, place) do
    [p, f, c, t, s] = for k <- [:pass, :fail, :crash, :timeout, :skip], do: Place.counted(place, k)
    line = "SUMMARY total #{tuple_size(files)} pass #{p} fail #{f} crash #{c} timeout #{t} skip #{s}"
    Records.record(line)
    Place.write_done(place, tuple_size(files), line)
    if f + c + t == 0, do: 0, else: 1
  end

  defp now(), do: System.monotonic_time(:second)
end
