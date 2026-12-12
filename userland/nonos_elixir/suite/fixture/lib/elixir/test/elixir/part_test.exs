Code.require_file("test_helper.exs", __DIR__)

defmodule Fixture.PartTest do
  use ExUnit.Case

  test "runs" do
    File.cd!("/")
    assert true
  end

  test "is left out by the list" do
    flunk("files.txt leaves this test out")
  end
end
