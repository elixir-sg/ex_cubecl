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
  test "buffer from binary roundtrips" do
    data = <<1.0::float-32-native, 2.0::float-32-native>>
    assert {:ok, buf} = ExCubecl.buffer(data, [2], :f32)
    assert {:ok, [2]} = ExCubecl.shape(buf)
    assert {:ok, "f32"} = ExCubecl.dtype(buf)
    assert {:ok, 8} = ExCubecl.size(buf)
    assert {:ok, ^data} = ExCubecl.read(buf)
  end

  test "mismatched byte size returns error" do
    assert {:error, reason} = ExCubecl.buffer(<<1, 2, 3>>, [4], :u8)
    assert reason =~ "expected"
  end

  test "invalid handle errors for size/shape/dtype" do
    bad = make_ref()
    assert {:error, "invalid buffer handle"} = ExCubecl.size(bad)
    assert {:error, "invalid buffer handle"} = ExCubecl.shape(bad)
    assert {:error, "invalid buffer handle"} = ExCubecl.dtype(bad)
  end
end
