defmodule ExCubeclEdgeRuntimeTest do
  use ExUnit.Case, async: false

  setup do
    _ = ExCubecl.select_runtime(:cpu)
    on_exit(fn -> _ = ExCubecl.select_runtime(:cpu) end)
    :ok
  end

  test "unknown kernel returns error" do
    {:ok, a} = ExCubecl.buffer([1.0], [1], :f32)
    {:ok, out} = ExCubecl.buffer([0.0], [1], :f32)
    assert {:error, msg} = ExCubecl.run_kernel("nope_kernel", [a], out)
    assert msg =~ "unknown kernel"
  end

  test "poll/wait invalid command id returns error" do
    assert {:error, _} = ExCubecl.poll(999_999_999)
    assert {:error, _} = ExCubecl.wait(999_999_999)
  end

  test "pipeline invalid id errors" do
    {:ok, a} = ExCubecl.buffer([1.0], [1], :f32)
    {:ok, out} = ExCubecl.buffer([0.0], [1], :f32)
    assert {:error, _} = ExCubecl.pipeline_add(999_999, "relu", [a], out)
    assert {:error, _} = ExCubecl.pipeline_run(999_999)
    assert {:error, _} = ExCubecl.pipeline_free(999_999)
  end
end
