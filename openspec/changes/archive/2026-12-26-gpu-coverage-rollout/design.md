# Design

## Context

See `proposal.md` for motivation. Current state (from code/specs): CPU fallback is default and implements all 24 kernels; GPU runtime selection is global (`runtime.rs`); `gpu.rs` dispatches all 24 kernels but only the 7 f32 compute kernels have CubeCL launch code (wgpu/cuda/metal/rocm), while 11 video and 6 audio kernels return explicit unsupported errors. `kernel_list()` is global (Option 1). Existing specs (`gpu-runtime`, `kernel-execution`) are the behavioral source of truth.

Constraints:
- No spec-level requirement change (B+A rollout and API shape are already aligned with current specs/decisions).
- CPU fallback must remain default and fully working.
- NIF safety: bounded work, clear errors, no panics across NIF boundary.

## Goals / Non-Goals

**Goals:**
- Make the GPU compute slice correct for real buffer sizes and verifiable.
- Keep global runtime selection and global kernel catalog (Option 1).
- Preserve explicit unsupported errors for GPU-unimplemented kernels while expanding real GPU coverage incrementally (B+A).
- Align runtime selection errors with "not built/enabled or not available" intent.

**Non-Goals:**
- Capability-aware kernel listing API (rejected; Option 1).
- Per-call/per-handle runtime selection (rejected; global selection stays).
- Persistent GPU-resident buffer storage in this change (CPU storage remains canonical; GPU path may upload/read back per call).
- Full video/audio GPU parity in one step without validation.

## Decisions

### 1) Rollout model: B+A with Option 1 contract
**Decision:** Keep global `kernel_list()` and return runtime-specific unsupported-operation errors for kernels not implemented on the selected GPU backend. Expand GPU implementations incrementally by category.

**Rationale:** Matches confirmed decisions and existing spec behavior; avoids API surface growth while making subset behavior explicit.

**Alternatives considered:**
- Option 2 (capability-aware reporting): clearer for planning but adds API and source-of-truth complexity now.
- Full parity before exposing subset: high risk for video/audio kernels and backend validation.

### 2) Fix compute GPU dispatch sizing
**Decision:** Replace fixed `CubeCount::Static(1,1,1)` launch shape with element-count-derived cube count (e.g. ceil(out_len / cube_dim)) for the 7 compute kernels; keep 1D cube dim (256) unless kernel requires otherwise.

**Rationale:** Current fixed count under-dispatches buffers > 256 elements. Sizing by output element count is the minimal correctness fix.

**Alternatives considered:**
- Leave fixed count: incorrect for real workloads.
- Vectorized/optimized launch tuning now: premature without correctness baseline.

### 3) Backend availability validation
**Decision:** Keep compile-time gating as the hard guard (`is_compiled`). For selected compiled backends, perform a lightweight runtime probe/initialization at selection or first use and surface a clear "not available" error when initialization fails; do not silently fall back.

**Rationale:** Satisfies spec intent ("not built/enabled or not available") without auto-switching runtimes.

**Alternatives considered:**
- Compiled-only check: simple but misses unavailable-device cases.
- Auto-fallback to CPU on unavailable GPU: hides selection failure and conflicts with explicit selection.

### 4) GPU coverage order
**Decision:** Harden compute kernels first (correctness + tests), then implement video kernels, then audio kernels. Each kernel keeps CPU fallback path and gains GPU implementation behind the same dispatch.

**Rationale:** Compute kernels are simplest (f32, uniform layout) and validate the CubeCL 0.11.3 launch path; video/audio require format/param-specific layouts.

**Alternatives considered:**
- Implement all categories in parallel: faster on paper, higher debugging surface.

### 5) Buffer/runtime interaction
**Decision:** Keep `Buffer` as `ResourceArc` with CPU-canonical bytes for now. GPU kernels upload inputs and read output back per invocation.

**Rationale:** Preserves existing buffer semantics/API and minimizes risk while enabling real GPU compute.

**Alternatives considered:**
- GPU-resident handles now: better performance but larger API/runtime redesign.

## Risks / Trade-offs

- [GPU launch API mismatch across CubeCL 0.11.x patch/runtime] -> Keep compute path small, compile-check feature-gated builds, validate on available backend.
- [Backend available but device init fails] -> Return clear unavailable error; keep CPU default/selectable.
- [Video/audio kernel GPU semantics diverge from CPU] -> Add per-kernel parity tests against CPU outputs/tolerances before claiming support.
- [Global runtime causes cross-process/test coupling] -> Keep explicit selection/reset in tests; document global behavior.
- [Per-call upload/readback overhead] -> Accept for correctness-first rollout; revisit with GPU-resident buffers later.

## Migration Plan

1. Fix compute dispatch sizing and add regression tests (CPU + feature-gated GPU where available).
2. Tighten runtime availability errors/probing; keep CPU default.
3. Implement next GPU kernel batches (video, then audio), removing unsupported errors per kernel as implemented.
4. Run CPU-default full verification and feature-gated backend checks; update changelog/docs only when behavior/support claims change.

Rollback: keep CPU fallback/default and retain unsupported-error paths for unvalidated GPU kernels.

## Open Questions

- Which backend is the first required runtime-validation target for real GPU execution in CI/dev (wgpu is the likely default candidate)?
