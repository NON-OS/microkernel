Code.require_file("test_helper.exs", __DIR__)

defmodule Fixture.FailTest do
  use ExUnit.Case

  test "holds" do
    assert [1, 2] == Enum.sort([2, 1])
  end

  test "does not hold" do
    assert 1 == 2
  end

  test "raises" do
    raise "a raise"
  end
end
