defmodule ExCubeclGpuCoverageTest do
  use ExUnit.Case, async: false

  setup do
    _ = ExCubecl.select_runtime(:cpu)
    on_exit(fn -> _ = ExCubecl.select_runtime(:cpu) end)
    :ok
  end

  test "compute kernels work for buffers larger than 256 elements (cpu default)" do
    n = 512
    a_data = Enum.map(1..n, &(&1 * 1.0))
    b_data = Enum.map(1..n, &(&1 * 2.0))
    {:ok, a} = ExCubecl.buffer(a_data, [n], :f32)
    {:ok, b} = ExCubecl.buffer(b_data, [n], :f32)
    {:ok, out} = ExCubecl.buffer(List.duplicate(0.0, n), [n], :f32)

    assert {:ok, _} = ExCubecl.run_kernel("elementwise_add", [a, b], out)
    {:ok, bin} = ExCubecl.read(out)
    vals = for <<v::float-32-native <- bin>>, do: v
    assert Enum.at(vals, 0) == 3.0
    assert Enum.at(vals, 511) == 1536.0
  end

  test "global kernel_list remains available" do
    {:ok, kernels} = ExCubecl.kernels()
    assert "elementwise_add" in kernels
    assert "pcm_mix" in kernels
  end
end
