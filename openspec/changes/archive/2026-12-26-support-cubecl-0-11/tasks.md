# Tasks

## 1. CubeCL dependency and runtime foundation

- [x] 1.1 Update `native/ex_cubecl_nif/Cargo.toml` (and lockfile) to depend on CubeCL `0.11.3` with feature mapping for `cpu` default and `wgpu`/`cuda`/`metal`/`rocm` backends; verify `cargo check --manifest-path native/ex_cubecl_nif/Cargo.toml` passes for the default CPU feature set.
- [x] 1.2 Add a Rust runtime abstraction module that resolves CPU fallback by default and exposes a backend selection point for compiled CubeCL backends; verify Rust unit tests cover default runtime resolution and unavailable-backend error mapping.
- [x] 1.3 Wire NIF initialization/runtime state to the new runtime abstraction without regressing existing NIF loading; verify `mix test test/ex_cubecl_test.exs` passes for baseline device/buffer smoke cases under CPU default.

## 2. Device/runtime selection API

- [x] 2.1 Implement NIF/Elixir API changes for runtime/backend selection and active-runtime device reporting/count (breaking changes allowed); verify ExUnit tests cover CPU-default behavior, successful supported-backend selection (feature-gated), and clear unavailable-backend errors.
- [x] 2.2 Update API docs/typespecs in `lib/ex_cubecl.ex` and `lib/ex_cubecl/nif.ex` for the runtime selection/device contract; verify `mix docs` (or `mix compile`) succeeds and the documented API matches the implemented function signatures.

## 3. Buffer storage compatibility

- [x] 3.1 Refactor buffer resource/storage internals to support CPU and CubeCL-backed runtime data while preserving handle-based shape/dtype/size/read semantics; verify Rust tests cover buffer metadata/byte-size behavior for supported dtypes.
- [x] 3.2 Update buffer NIF error handling for invalid dtype/shape/handle cases across runtimes; verify ExUnit tests cover create/read/inspect success paths and invalid dtype/invalid handle errors under CPU default.

## 4. Kernel and pipeline execution

- [x] 4.1 Route kernel catalog and `run_kernel` execution through runtime dispatch, keeping CPU implementations as fallback and adding CubeCL 0.11.3 GPU execution paths for supported kernels; verify ExUnit/Rust tests cover kernel list, successful CPU kernel execution, unknown-kernel errors, and unsupported-backend/kernel errors.
- [x] 4.2 Implement/adjust GPU-capable execution for the existing kernel set by category (compute, video, audio) with explicit unsupported-operation reporting where a backend/kernel path is unavailable; verify targeted tests exist per category and pass on CPU, and GPU-feature runs are guarded/marked for available backends.
- [x] 4.3 Align pipeline and async command execution with runtime dispatch and consistent status/error reporting; verify ExUnit tests cover valid pipeline execution order, invalid-step errors, and submit/poll/wait completion behavior.

## 5. Media/transcode alignment and project cleanup

- [x] 5.1 Align media/transcode NIF/Elixir contracts and error handling with the updated runtime model (including clear unsupported/stub behavior where applicable); verify existing media/transcode tests pass or are updated to match the clarified contract.
- [x] 5.2 Resolve codebase drift and "all scopes" cleanup: align versions in `mix.exs`/Cargo/README/changelog, update guides for runtime/backend selection and breaking changes, and clean up affected module structure/docs; verify `mix test` and `cargo test --manifest-path native/ex_cubecl_nif/Cargo.toml` pass on CPU default and docs/version references are consistent.

## 6. Integration verification

- [x] 6.1 Run full CPU-default verification (`mix test`, `cargo test --manifest-path native/ex_cubecl_nif/Cargo.toml`, and project lint/format checks used by the repo) and verify all pass.
- [x] 6.2 Run feature-gated backend build/checks for each supported GPU backend available in the environment (wgpu/cuda/metal/rocm) and verify unavailable-toolchain cases are documented/report clear errors rather than silent misconfiguration.
