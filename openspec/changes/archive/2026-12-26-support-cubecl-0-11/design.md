# Design

## Context

See `proposal.md` for motivation and `specs/` for behavioral requirements. The current codebase exposes a GPU-shaped Elixir API (`ExCubecl.*`) backed by a Rustler NIF that executes CPU implementations only. CubeCL is not currently wired as a dependency (commented placeholder for `0.10`), while runtime/docs present mixed version signals (mix 0.8.0, Cargo 0.7.0, README references 0.5.0). The change must integrate CubeCL `0.11.3` for selected GPU backends, keep CPU fallback as default, and allow breaking API changes.

Constraints:
- BEAM/NIF safety: NIF calls must remain bounded and return clear errors; no unsafe resource lifecycle assumptions.
- Existing buffer handles are Rustler `ResourceArc` references; public behavior relies on handle-based inspect/read/use.
- Backend availability is platform/toolchain dependent (wgpu/cuda/metal/rocm).
- "All scopes" improvement requested, but no FFmpeg system integration is required unless needed for correctness.

## Goals / Non-Goals

**Goals:**
- Add a real runtime abstraction with CPU fallback default and CubeCL 0.11.3 GPU backends (`wgpu`, `cuda`, `metal`, `rocm`) behind build/runtime selection.
- Make device reporting, buffer operations, kernel execution, and pipelines work consistently across CPU and selected GPU runtimes per specs.
- Align package/version/docs/build metadata and improve error handling/tests for the new runtime matrix.
- Keep implementation modular so backend/runtime-specific code is isolated from Elixir-facing NIF entrypoints.

**Non-Goals:**
- Implementing new media codecs/FFmpeg integration beyond existing stubs/behavior alignment.
- Guaranteeing every kernel is accelerated on every GPU backend in the first pass; unsupported backend/kernel combinations must return clear errors (per spec).
- Introducing distributed execution or multi-node scheduling.

## Decisions

### 1) Runtime abstraction with explicit default CPU
**Decision:** Introduce a Rust runtime layer that resolves an active runtime (CPU or a selected CubeCL backend) and dispatches device/buffer/kernel operations through it. CPU is the default when no explicit selection is made.

**Rationale:** Preserves existing local fallback behavior while making GPU support real. Central dispatch reduces feature-flag branching across NIF functions.

**Alternatives considered:**
- Compile-time only backend selection: simpler but cannot satisfy runtime selection/error reporting cleanly and makes tests harder.
- Keep CPU-only path and only bump deps: does not meet requested CubeCL 0.11.3 GPU dispatch.

### 2) Backend selection surface (breaking-allowed)
**Decision:** Add an explicit runtime selection/control surface in the Elixir API and NIF (name/shape finalized during implementation) plus configuration/env default. Selection validates that the backend was compiled in and is available; invalid/unavailable selections return explicit errors.

**Rationale:** Meets spec scenarios for selected/unavailable backends and keeps default CPU deterministic.

**Alternatives considered:**
- Implicit "best available GPU" auto-selection: convenient but conflicts with "CPU fallback as default" and can surprise users.

### 3) CubeCL 0.11.3 integration behind Cargo features
**Decision:** Add `cubecl = 0.11.3` (exact feature mapping confirmed against CubeCL 0.11.3 docs during implementation) and map crate features (`wgpu`, `cuda`, `metal`, `rocm`, `gpu`, `cpu`) to CubeCL backends. Keep `cpu` default feature.

**Rationale:** Matches requested backend matrix and avoids forcing GPU toolchains on default installs.

**Alternatives considered:**
- Enable all GPU backends by default: breaks portability/builds on systems without required toolchains.
- Stay on commented/older CubeCL: does not satisfy request.

### 4) Buffer representation supports CPU and GPU storage
**Decision:** Keep `ResourceArc<Buffer>` as the public handle but evolve internal buffer storage to represent CPU bytes and GPU-resident handles/metadata needed by CubeCL. `buffer_read` materializes bytes from the active storage; metadata (`shape`/`dtype`/`size`) remains authoritative.

**Rationale:** Preserves handle semantics required by specs and existing Elixir usage while enabling real GPU execution.

**Alternatives considered:**
- Separate GPU-only buffer type: would fragment API and complicate pipelines.
- Always mirror full data on CPU: simpler but wastes memory and hides GPU residency issues.

### 5) Kernel dispatch strategy
**Decision:** Maintain a stable kernel registry/names. Dispatch by kernel name to runtime-specific implementations: existing CPU kernels remain the CPU fallback path; CubeCL GPU implementations are added for the kernel set using CubeCL 0.11.3 APIs. If a kernel is not implemented for the selected backend, return a clear unsupported-operation error.

**Rationale:** Keeps external kernel naming stable while allowing incremental but explicit GPU coverage.

**Alternatives considered:**
- Single monolithic `execute_kernel` with ad-hoc backend branches: harder to maintain/test.
- Drop unsupported kernels: would regress API/capability surface.

### 6) API/version/docs cleanup (breaking allowed)
**Decision:** Align versions across `mix.exs`, Cargo crate, README/guides/changelog and update public API docs for any runtime-selection/breaking changes. Add/adjust tests for CPU default, backend selection errors, and kernel/buffer/pipeline contracts.

**Rationale:** "All scopes" improvement and current version drift create user confusion.

**Alternatives considered:**
- Minimal code-only change: leaves known drift and weakens operability.

## Risks / Trade-offs

- [CubeCL 0.11.3 API differs from assumptions] → Confirm crate features/API against 0.11.3 during implementation; isolate CubeCL-specific code behind runtime modules/adapters.
- [Backend toolchain availability varies by OS/CI] → Keep CPU default; gate GPU tests by feature/runtime availability; document supported build matrix.
- [GPU kernel parity is large (24 kernels across backends)] → Implement by priority (core compute first, then video/audio) and return explicit unsupported errors for gaps; track coverage in tests/docs.
- [NIF blocking/performance on large transfers or GPU sync] → Keep operations bounded where possible; document synchronous behavior and consider dirty-scheduler/offload strategy for heavy paths if needed.
- [Breaking API changes impact users] → Document migration in README/changelog and provide clear errors/messages.

## Migration Plan

1. Add CubeCL 0.11.3 dependencies/features and runtime abstraction (CPU default unchanged).
2. Introduce runtime selection/config and update device info/count behavior.
3. Move buffer/kernel/pipeline execution to runtime dispatch; add CubeCL GPU implementations.
4. Update Elixir API/NIF wrappers, docs, guides, changelog, and version metadata.
5. Run/extend tests (Elixir + Rust) for CPU default and feature-gated backend paths; validate build matrix.

Rollback: revert to CPU-only runtime path and remove CubeCL backend selection/features; keep buffer API compatibility layer if possible.

## Open Questions

- Exact CubeCL 0.11.3 Cargo feature names and runtime client initialization API for each backend need confirmation against upstream docs/crate metadata during implementation (does not change the selected approach or spec requirements).
