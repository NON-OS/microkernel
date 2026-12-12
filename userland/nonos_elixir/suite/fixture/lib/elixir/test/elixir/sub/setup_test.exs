Code.require_file("../test_helper.exs", __DIR__)

defmodule Fixture.SetupTest do
  use ExUnit.Case

  setup_all do
    raise "setup_all fails"
  end

  test "never runs" do
    assert true
  end
end
