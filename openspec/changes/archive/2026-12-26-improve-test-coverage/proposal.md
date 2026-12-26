# Proposal

## Why

The codebase has grown to cover runtime selection, buffers, kernels, pipelines, media/transcode stubs, and FFI surfaces, but test coverage is uneven (recent runtime/GPU-path tests are small and some edge/error paths are lightly exercised). Improving coverage now reduces regressions as CubeCL/runtime support evolves.

## What Changes

- Add `mix test --cover` as the standard coverage workflow for the project (documented/usable via Mix config as needed) and use it to identify gaps.
- Expand ExUnit tests across the whole codebase (Elixir API, NIF-facing behavior, buffers, kernels, pipelines/async commands, media/video/audio/filter/transcode stubs, and error paths).
- Add edge-case tests for invalid inputs, boundary values, unsupported runtime/backend paths, resource-handle errors, and stateful/global-runtime behavior.
- Gate hardware/system-dependent cases (real GPU backends, FFmpeg/system libs) so the default test suite remains reliable; run them only when available.
- No production behavior changes intended; tests/docs/config may be adjusted to support coverage and determinism.

## Capabilities

### New Capabilities
<!-- None. -->

### Modified Capabilities
<!-- None. No spec-level product behavior changes; this change improves test coverage and edge-case validation. -->

## Impact

- **Tests**: `test/**` (new/expanded ExUnit cases, edge-case fixtures/helpers as needed).
- **Mix config**: `mix.exs` / test config may be updated for `mix test --cover` workflow and coverage settings.
- **CI/dev workflow**: documentation/commands for running coverage (default suite remains hardware-independent).
- **Code (only if needed for testability):** minimal, behavior-preserving adjustments to expose deterministic seams; no intended API/behavior changes.
