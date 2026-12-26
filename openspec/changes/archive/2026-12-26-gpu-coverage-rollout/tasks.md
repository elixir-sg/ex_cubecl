# Tasks

## 1. GPU compute dispatch correctness

- [x] 1.1 Fix CubeCL compute kernel launch sizing in `native/ex_cubecl_nif/src/gpu.rs` to dispatch by output element count (not a fixed single cube) and verify Rust/ExUnit tests cover compute kernels for buffers larger than 256 elements on CPU default and (when available) selected GPU backend.
- [x] 1.2 Add/adjust compute-kernel parity tests for `elementwise_add/mul/sub/div/relu/sigmoid/tanh` to confirm GPU path matches expected results (or returns clear unsupported error when backend unavailable) and verify targeted tests pass.

## 2. Runtime availability and selection semantics

- [x] 2.1 Tighten runtime selection in `native/ex_cubecl_nif/src/runtime.rs` so unavailable compiled backends return a clear "not available" error (probe/init where feasible) without silent fallback; verify unit/ExUnit tests cover compiled-but-unavailable and uncompiled backend cases.
- [x] 2.2 Update runtime-facing docs/comments in `lib/ex_cubecl.ex` and `native/ex_cubecl_nif/src/runtime.rs` to reflect global runtime selection and availability error behavior; verify `mix compile` succeeds.

## 3. Video kernel GPU coverage rollout

- [x] 3.1 Implement CubeCL GPU execution for the next video kernel batch (starting with `yuv_to_rgb`, `overlay_alpha`, `video_mix`) while keeping explicit unsupported errors for kernels not yet implemented; verify per-kernel tests pass on CPU and GPU runs are guarded/validated when a backend is available.
- [x] 3.2 Implement remaining video GPU kernels (`gaussian_blur`, `bicubic_scale`, `lut_apply`, `chroma_key`, `sharpen`, `brightness_contrast`, `denoise`, `video_crop`) with parity-oriented tests and clear unsupported errors only for any intentionally deferred case; verify category tests pass.

## 4. Audio kernel GPU coverage rollout

- [x] 4.1 Implement CubeCL GPU execution for audio kernels (`pcm_mix`, `pcm_normalize`, `biquad_filter`, `fft_convolve`, `resample_linear`, `dynamics_compress`) incrementally, preserving CPU fallback and clear unsupported errors for unimplemented backend/kernel paths; verify per-kernel tests pass on CPU and GPU runs are guarded/validated when available.
- [x] 4.2 Update changelog/README notes for actual GPU kernel coverage (subset/parity status) and verify docs match implemented behavior.

## 5. Integration verification

- [x] 5.1 Run CPU-default verification (`cargo test --manifest-path native/ex_cubecl_nif/Cargo.toml` and `mix test`) and verify all pass.
- [x] 5.2 Run feature-gated backend build/checks for available backends (prefer `wgpu` when present) and verify unsupported/unavailable cases report clear errors.
