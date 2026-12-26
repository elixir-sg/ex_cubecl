# Design

## Context

See `proposal.md` for motivation. The repo currently has 7 ExUnit test files (~3.8k LOC) covering core buffers/kernels/pipelines, phase-2 media kernels, and small runtime/gpu-coverage checks. There is no `test_coverage` config in `mix.exs`; coverage is run manually via ExUnit's built-in cover. Some recent behaviors (global runtime selection, runtime-aware device info, invalid-handle error returns, GPU-dispatch functional fallbacks) have limited edge-case coverage.

Constraints:
- Default test run must remain reliable without real GPU hardware or FFmpeg/system media libraries.
- Runtime selection is global NIF state (`async: false` or explicit reset required for runtime-mutating tests).
- No product behavior changes intended.

## Goals / Non-Goals

**Goals:**
- Establish `mix test --cover` as the supported coverage workflow (Mix config/docs as needed).
- Increase meaningful coverage across all public modules and key NIF error paths, with edge cases prioritized over happy-path duplication.
- Keep tests deterministic and isolated (especially runtime-global state).

**Non-Goals:**
- Adding external coverage services (e.g. Coveralls) unless later requested.
- Requiring real GPU/FFmpeg in default CI/local runs.
- Changing public API/behavior except behavior-preserving testability tweaks if strictly necessary.

## Decisions

### 1) Use built-in ExUnit coverage
**Decision:** Use `mix test --cover` (Elixir/ExUnit built-in) and add `test_coverage` configuration in `mix.exs` only if needed for practical defaults (e.g. output/ignore patterns). Do not add new deps.

**Rationale:** Matches user request and keeps toolchain simple.

**Alternatives considered:**
- ExCoveralls: richer reports/CI integration but adds dependency and config not requested.

### 2) Coverage by module/risk map, not a single blanket number
**Decision:** Drive test additions by module/risk gaps observed from `mix test --cover` output: NIF error contracts, runtime selection, buffer validation/handles, kernel/pipeline command errors, media/video/audio/filter/transcode stub edges, and command/pipeline edge paths.

**Rationale:** "As much as possible" needs prioritization; cover-reported gaps make work concrete.

**Alternatives considered:**
- Hard global threshold immediately: may force low-value tests before baseline is known.

### 3) Deterministic isolation for global runtime
**Decision:** Runtime-mutating tests use `async: false` and reset runtime to CPU in setup/on_exit (pattern already used).

**Rationale:** Prevents cross-test flakiness from global NIF state.

**Alternatives considered:**
- Serialize entire suite: safe but slow/unnecessary.

### 4) Guard environment-dependent paths
**Decision:** Keep GPU-hardware/FFmpeg-dependent cases guarded by runtime checks/tags; default suite exercises CPU fallback and stub contracts.

**Rationale:** Whole-codebase coverage without making default runs flaky.

**Alternatives considered:**
- Always run hardware tests: unreliable.

## Risks / Trade-offs

- [Coverage chasing creates brittle tests] -> Assert observable contracts/errors, not implementation details.
- [Global runtime state flakes] -> Isolate/reset runtime and keep runtime tests synchronous.
- [NIF edge cases crash instead of returning errors] -> Add tests that expect `{:error, reason}`/safe exceptions and fix only when behavior-preserving and necessary.
- ["Whole codebase" is open-ended] -> Use cover report to select highest-value missing lines/branches first.

## Migration Plan

1. Add/confirm cover workflow (`mix test --cover`) and record baseline gaps.
2. Add edge-case tests by module group (runtime/device, buffer/handles, kernels/pipelines, media/audio/video/filter/transcode, FFI/NIF contracts).
3. Run `mix test --cover` and default `mix test`; adjust only for determinism/testability.

Rollback: revert added tests/config only (no production behavior changes planned).

## Open Questions

- If cover baseline reveals unreachable/dead branches, should those be removed or explicitly left as defensive code? (Can be decided during implementation per case.)
