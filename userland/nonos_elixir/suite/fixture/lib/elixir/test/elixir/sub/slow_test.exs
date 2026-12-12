Code.require_file("../test_helper.exs", __DIR__)

defmodule Fixture.SlowTest do
  use ExUnit.Case

  test "runs past the limit of the file" do
    Process.sleep(:infinity)
  end
end
