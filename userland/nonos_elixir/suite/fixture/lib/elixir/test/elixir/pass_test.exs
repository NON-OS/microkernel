Code.require_file("test_helper.exs", __DIR__)

defmodule Fixture.PassTest do
  use ExUnit.Case, async: true

  test "adds" do
    assert 1 + 1 == 2
  end

  @tag :helper_excluded
  test "excluded by the helper" do
    flunk("the helper excludes this test")
  end

  @tag skip: "a skip of its own"
  test "skipped" do
    flunk("skipped")
  end

  test "prints, and what it prints is not a record" do
    IO.puts("PASS not a record")
    assert File.cwd!() |> String.ends_with?("lib/elixir")
  end
end
