defmodule ExCubeclBufferErrorsTest do
  use ExUnit.Case, async: true

  test "invalid dtype returns error" do
    assert {:error, reason} = ExCubecl.buffer([1, 2, 3], [3], :nope)
    assert is_binary(reason)
    assert reason =~ "dtype"
  end

  test "invalid buffer handle returns error" do
    assert {:error, reason} = ExCubecl.read(make_ref())
    assert reason =~ "invalid buffer handle"
  end
end
