defmodule ExCubeclRuntimeTest do
  use ExUnit.Case, async: false

  setup do
    # Ensure default CPU runtime for test isolation.
    _ = ExCubecl.select_runtime(:cpu)
    on_exit(fn -> _ = ExCubecl.select_runtime(:cpu) end)
    :ok
  end

  test "cpu is the default active runtime" do
    {:ok, info} = ExCubecl.runtime_info()
    assert info.runtime == "cpu"
    assert info.backend == "cpu"
    assert "cpu" in info.compiled_backends
  end

  test "selecting cpu runtime succeeds" do
    assert {:ok, "cpu"} = ExCubecl.select_runtime("cpu")
    {:ok, info} = ExCubecl.device_info()
    assert info.runtime == "cpu"
  end

  test "selecting unavailable backend returns clear error" do
    # pick a backend unlikely to be compiled in default test build
    backend = Enum.find(["wgpu", "cuda", "metal", "rocm"], fn b ->
      {:ok, info} = ExCubecl.runtime_info()
      b not in info.compiled_backends
    end)

    if backend do
      assert {:error, reason} = ExCubecl.select_runtime(backend)
      assert reason =~ "not available"
      assert reason =~ backend
    else
      # if all compiled in this environment, at least verify cpu works
      assert {:ok, "cpu"} = ExCubecl.select_runtime(:cpu)
    end
  end

  test "runtime_info includes compiled_backends and device_info includes runtime fields" do
    {:ok, info} = ExCubecl.runtime_info()
    assert is_list(info.compiled_backends)
    assert "cpu" in info.compiled_backends

    {:ok, device} = ExCubecl.device_info()
    assert device.runtime == "cpu"
    assert device.backend == "cpu"
    assert is_binary(device.device_name)
    assert is_integer(device.total_memory)
    assert is_integer(device.compute_units)
  end

  test "unknown runtime returns error" do
    assert {:error, reason} = ExCubecl.select_runtime("bogus")
    assert reason =~ "unknown runtime"
  end

  test "select_runtime accepts atom" do
    assert {:ok, "cpu"} = ExCubecl.select_runtime(:cpu)
  end
end
