# Proposal

## Why

ExCubecl currently ships a CPU-fallback NIF with CubeCL integration commented out (Cargo references CubeCL 0.10) while the public API/docs present a GPU compute runtime. Integrating CubeCL 0.11.3 for selected backends, while keeping CPU fallback as the default, makes the runtime behavior match the project's direction and unblocks real GPU execution without removing the existing local/dev fallback path.

## What Changes

- **BREAKING**: Integrate CubeCL `0.11.3` as the GPU compute dependency and wire runtime dispatch to real CubeCL backends for selected features (`wgpu`, `cuda`, `metal`, `rocm`) while keeping `cpu` as the default fallback.
- **BREAKING**: Update the Elixir/Rust NIF contract and runtime-facing APIs as needed to support backend selection, device/runtime reporting, and GPU-backed execution (public API may change where required by the new runtime model).
- Add a runtime/backend selection model that prefers CPU fallback by default and uses a selected CubeCL backend when explicitly enabled/supported.
- Implement GPU-capable kernel execution paths for the existing kernel set (compute/video/audio kernels) with clear behavior when a kernel or backend path is unavailable.
- Keep buffer resource semantics (Rust-managed resource refs, shape/dtype/size/read behavior) consistent across CPU and GPU-backed execution.
- Improve codebase quality across scopes requested for this change: align version/docs metadata, clean up NIF/runtime structure, improve error handling, expand/adjust tests for CPU+backend-specific behavior, and update CI/build/docs for the CubeCL 0.11.3 feature matrix.
- Update documentation/guides/changelog to reflect actual runtime support, backend features, and any breaking API changes.

## Capabilities

### New Capabilities
- `gpu-runtime`: GPU/CPU runtime selection and device reporting, including CubeCL 0.11.3 backend feature support (`wgpu`, `cuda`, `metal`, `rocm`) with CPU fallback as the default.
- `buffer-storage`: Buffer creation and inspection semantics for typed tensor data across CPU and CubeCL-backed runtimes.
- `kernel-execution`: Named kernel execution, kernel listing, and pipeline execution behavior across CPU and CubeCL-backed runtimes.

### Modified Capabilities
<!-- None (no existing OpenSpec specs). -->

## Impact

- **Elixir API**: `ExCubecl` public functions (device info/count, buffer/kernel/pipeline behavior, error surfaces) may change; docs and examples must be updated accordingly.
- **Rust NIF**: `native/ex_cubecl_nif/src/lib.rs`, `types.rs`, `kernels.rs`, `kernels_cpu.rs` (and new runtime/kernel modules as needed) for CubeCL 0.11.3 integration, backend dispatch, and execution/error handling.
- **Dependencies/build**: `native/ex_cubecl_nif/Cargo.toml`/lock, `mix.exs`/`mix.lock`, feature flags, and Rustler/NIF build configuration for backend feature matrix.
- **Media/transcode/pipeline**: existing media and transcoding modules/NIF stubs may need contract/behavior alignment as part of the runtime and codebase cleanup (no new FFmpeg integration is required by this change unless needed for correctness).
- **Tests/docs/CI**: ExUnit tests, Rust tests, README/guides/changelog, and GitHub workflow/build instructions will need updates for new runtime behavior and supported backends.
