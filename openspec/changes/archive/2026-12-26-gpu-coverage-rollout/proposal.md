# Proposal

## Why

CubeCL 0.11.3 backend/runtime wiring is in place, but GPU kernel coverage is uneven: 7 compute kernels have real GPU launch paths while 11 video and 6 audio kernels return unsupported-on-GPU errors. The current GPU compute path also has correctness/validation gaps (dispatch sizing, runtime availability checks) that should be closed as coverage expands.

## What Changes

- Roll out GPU kernel coverage using **B + A together**: keep an explicit supported GPU subset now, while expanding real CubeCL GPU kernel implementations over time toward full parity.
- Keep **Option 1 API contract**: `kernel_list()` remains the global kernel catalog; GPU-unsupported kernels return clear runtime-specific unsupported-operation errors.
- Keep **global runtime selection** (`select_runtime/1`, CPU default) as the intended API shape.
- Fix GPU compute dispatch correctness for real workloads (cube/grid sizing relative to element count; validate launch/readback behavior).
- Align runtime selection/validation with spec intent for unavailable backends (clear error when backend is not built/enabled or not available).
- Expand GPU implementations incrementally by category (compute hardening first, then video/audio kernels), with tests/verification per category and CPU fallback preserved.

## Capabilities

### New Capabilities
<!-- None. -->

### Modified Capabilities
<!-- None. No spec-level requirement changes; this change implements existing runtime/kernel contracts and closes implementation gaps. -->

## Impact

- **Rust NIF**: `native/ex_cubecl_nif/src/gpu.rs` (kernel launches, dispatch sizing, backend coverage), `runtime.rs` (availability/selection behavior), `lib.rs`/`types.rs` as needed for GPU execution correctness.
- **Elixir API**: no planned public API shape change (`kernel_list`, `select_runtime`, runtime info remain global).
- **Specs/contracts**: existing `gpu-runtime` and `kernel-execution` specs remain the source of truth; implementation must satisfy current scenarios.
- **Tests/verification**: Rust/ExUnit coverage for compute GPU path correctness, unsupported-backend/kernel errors, and CPU-default regression safety; backend-matrix/runtime validation where toolchains/hardware exist.
