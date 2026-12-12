Code.require_file("../test_helper.exs", __DIR__)

defmodule Fixture.HaltTest do
  use ExUnit.Case

  test "ends the emulator" do
    System.halt(3)
  end
end
