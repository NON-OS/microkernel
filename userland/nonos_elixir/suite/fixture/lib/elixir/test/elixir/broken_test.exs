Code.require_file("test_helper.exs", __DIR__)

defmodule Fixture.BrokenTest do
  use ExUnit.Case

  test "does not compile" do
    undefined_variable_here
  end
end
