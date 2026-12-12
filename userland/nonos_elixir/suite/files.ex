# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The file list, files.txt (tools/nonos_elixir/select.py writes it): a line
# `run NAME` for a test file to run; `part NAME LINE: WHY` after it for a
# test of that file left out, the one whose body holds LINE (ExUnit leaves
# it out with a location filter, as `mix test FILE:LINE` names a test);
# `skip NAME: WHY` for a file left out, with its reason; `#` for a comment.
# NAME is the path of the file under lib/elixir/test/elixir, with no space
# or colon. Read as a tuple of {NAME, {:run, [LINE]} | {:skip, WHY}}, one
# element a file, in the order of the list.
defmodule ElixirTest.Files do
  def read(file) do
    case File.read(file) do
      {:ok, text} -> lines(String.split(text, "\n"), [])
      {:error, why} -> {:error, :file.format_error(why)}
    end
  end

  defp lines([], []), do: {:error, "no file"}
  defp lines([], acc), do: {:ok, acc |> Enum.reverse() |> List.to_tuple()}
  defp lines(["" | rest], acc), do: lines(rest, acc)
  defp lines(["#" <> _ | rest], acc), do: lines(rest, acc)

  defp lines(["run " <> name | rest], acc) do
    if name?(name), do: lines(rest, [{name, {:run, []}} | acc]), else: {:error, "not a file name: " <> name}
  end

  defp lines(["part " <> line | rest], [{name, {:run, parts}} | acc] = all) do
    with [^name, at_why] <- String.split(line, " ", parts: 2),
         [at, why] when why != "" <- String.split(at_why, ": ", parts: 2),
         {n, ""} when n > 0 <- Integer.parse(at) do
      lines(rest, [{name, {:run, parts ++ [n]}} | acc])
    else
      _ -> {:error, "not a part of #{elem(hd(all), 0)}: " <> line}
    end
  end

  defp lines(["skip " <> line | rest], acc) do
    case String.split(line, ": ", parts: 2) do
      [name, why] when why != "" ->
        if name?(name), do: lines(rest, [{name, {:skip, why}} | acc]), else: {:error, "not a file name: " <> name}

      _ ->
        {:error, "a skip with no reason: " <> line}
    end
  end

  defp lines([line | _], _acc), do: {:error, "not a line of the list: " <> line}

  defp name?(name) do
    String.ends_with?(name, "_test.exs") and not String.contains?(name, [" ", ":", "\t", ".."]) and
      not String.starts_with?(name, "/")
  end
end
