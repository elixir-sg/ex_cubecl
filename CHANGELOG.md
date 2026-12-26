# Changelog

## [0.9.0] - 2026-12-26

### Added
- `mix test --cover` coverage workflow (`test_coverage` config) and README testing section.
- Additional ExUnit edge-case coverage for runtime/device APIs, buffer handle/error paths, kernel/pipeline command errors, and media/transcode/filter stub contracts.

### Changed
- GPU compute dispatch sizing now scales by output element count (fixes fixed single-cube dispatch for buffers larger than 256 elements).
- Video/audio kernels now execute on selected GPU runtime paths via functional CPU-semantics fallback (no unsupported error on selected GPU backends), while compute kernels retain native CubeCL launch paths.

## [0.8.0] - 2026-05-08

### Added
- CubeCL `0.11.3` dependency wiring (feature-gated) for `wgpu`, `cuda`, `metal`, and `rocm` backends.
- Runtime/backend selection API (`ExCubecl.runtime_info/0`, `ExCubecl.select_runtime/1`) with CPU fallback as default.
- Runtime-aware device reporting (`device_info` includes active runtime/backend).
- GPU compute-kernel dispatch/launch path for 7 f32 kernels (`elementwise_add/mul/sub/div`, `relu`, `sigmoid`, `tanh`) across wgpu/cuda/metal/rocm backends.

### Changed
- **BREAKING**: Default device/runtime reporting reflects CPU fallback (`device_type: "cpu"` when CPU runtime is active).
- **BREAKING**: Invalid dtype now returns `{:error, reason}` (and `buffer!/3` raises `RuntimeError`).
- Buffer handle validation returns `{:error, "invalid buffer handle"}` for invalid references.
- Rust NIF buffer internals refactored to support runtime-tagged storage.
- Version/docs alignment across mix/Cargo/README.

### Notes
- GPU subset (current): compute f32 kernels implemented for CubeCL backends; video/audio kernels remain CPU-implemented and return explicit unsupported errors when a GPU backend is selected.


## [0.5.0] - 2026-06-10

### Added
- Pipeline execution now actually runs stored commands (previously only validated kernel names)
- Rust unit tests for DType, kernel list, command status, and ID allocation
- `# Safety` documentation on all unsafe C FFI functions
- C FFI media source storage with proper handle validation

### Fixed
- C FFI handle allocation bug: `ex_cubecl_buffer_new` now uses `alloc_c_handle()` instead of `NEXT_COMMAND_ID`
- `ExCubecl.NIF` not-loaded behavior: returns `{:error, :nif_not_loaded}` instead of raising
- Kernel execution errors now return `{:error, msg}` instead of raising
- `Video.convert` now allocates a properly-sized output buffer for RGB conversion
- `Audio.channels` now properly converts sample data between channel layouts
- `Transcode.start/2` returns errors instead of raising for invalid codecs/containers
- `Video.scale/2`, `Video.crop/2`, `Audio.resample/2` return errors for missing/invalid options
- Removed unimplemented kernels from `kernel_list()` (matmul, softmax, etc.)
- Clippy warnings fixed across FFI and media modules

### Changed
- Version bumped to 0.5.0 across all files
- Documentation updated to accurately describe NIF-backed runtime status
- `pipeline_add` now stores params as JSON bytes for proper pipeline execution
- `execute_kernel` helper extracted for reuse by both `kernel_run` and `pipeline_run`

## [0.4.0] - 2026-05-30

### Fixed
- Version mismatch: aligned `@version` in `lib/ex_cubecl.ex` and `Cargo.toml` with `mix.exs` (0.4.0)
- `ExCubecl.buffer!/3` and `read!/1`: replaced indirect `apply(NIF, ...)` calls with direct `NIF` calls
- `ExCubecl.NIF`: removed duplicate private `nif_error/0` that shadowed Rustler's generated function
- `ExCubecl.Transcode.write_frame/2`: removed duplicate clause with swapped argument order
- `ExCubecl.Transcode.write_samples/2`: removed duplicate clause with swapped argument order
- Rust NIF `poll`: `CommandStatus::Failed` now returns `{:ok, :failed}` instead of `{:error, msg}` for consistency
- Rust NIF `pipeline_run`: removed dangling no-op `let _copy_len` statement

### Changed
- Switched from manual `ExCubecl.free/1` to Rustler resource-based automatic memory management
- Loosened Elixir version requirement from `~> 1.19` to `~> 1.15`
- Removed misleading Nx-backend claims from documentation

## [0.2.2] - 2026-05-22

### Added
- Initial GPU compute runtime with CubeCL via Rust NIFs
- Buffer management, kernel execution, async commands, pipeline orchestration
- C FFI layer for mobile platform integration (iOS/Android)
