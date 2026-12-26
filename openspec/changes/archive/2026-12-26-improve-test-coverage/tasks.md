# Tasks

## 1. Coverage workflow and baseline

- [x] 1.1 Add/confirm `mix test --cover` workflow in `mix.exs` (test_coverage config only if needed) and document the command in `README.md`; verify `mix test --cover` runs on CPU default.
- [x] 1.2 Capture baseline module coverage gaps (from cover output) and add/adjust tests in the same pass for any immediately obvious missing error-path assertions; verify new tests pass.

## 2. Runtime and device edge cases

- [x] 2.1 Add ExUnit tests for runtime selection/device APIs (atom/string inputs, unknown runtime, unavailable compiled backend cases, device_info/runtime_info keys, global-runtime reset isolation); verify `mix test test/ex_cubecl_runtime_test.exs` passes.
- [x] 2.2 Add tests for NIF/runtime error surfaces (invalid arguments where safe, unsupported backend selection) with `async: false` where global state is involved; verify targeted runtime tests pass.

## 3. Buffer and resource-handle edge cases

- [x] 3.1 Add tests for buffer creation/read/shape/dtype/size edge cases (empty/large shapes, binary input, dtype roundtrips, mismatched byte sizes, invalid dtype/handle errors for read/shape/size/dtype); verify buffer-related tests pass.
- [x] 3.2 Add tests for command/resource lifecycle edges (wait/poll unknown ids, double-free or invalid pipeline ids where applicable, buffer handle reuse after operations) and document any expected error contracts in test names/assertions; verify targeted tests pass.

## 4. Kernel, pipeline, and async edge cases

- [x] 4.1 Add tests for kernel dispatch edge cases (unknown kernel, unsupported GPU-selected runtime path behavior, >256-element compute kernels, param handling, pipeline invalid-step errors); verify kernel/pipeline tests pass.
- [x] 4.2 Add async command/pipeline edge tests (submit/poll/wait status transitions, invalid command ids, pipeline run ordering/error stops) and keep runtime-mutating cases isolated; verify targeted tests pass.

## 5. Media, video, audio, filter, and transcode edge cases

- [x] 5.1 Add edge-case tests for Video/Audio/Filter APIs (invalid dimensions/rates/channels/options, boundary values, unsupported conversions) and verify module tests pass on CPU default.
- [x] 5.2 Add edge-case tests for Media/Transcode/MediaPipeline stub contracts (unsupported/invalid inputs, lifecycle calls, guarded environment-dependent paths) and verify tests pass without FFmpeg/GPU hardware.

## 6. Integration verification

- [x] 6.1 Run full `mix test` and `mix test --cover` on CPU default and verify all pass; record remaining uncovered gaps as follow-up notes if any.
- [x] 6.2 Run `cargo test --manifest-path native/ex_cubecl_nif/Cargo.toml` and verify Rust tests pass (no regressions from test-support changes).
