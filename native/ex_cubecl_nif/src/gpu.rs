//! CubeCL 0.11.3 GPU dispatch (feature-gated).

use crate::runtime::RuntimeKind;
use crate::types::{validate_f32_buffers, Buffer};
use rustler::ResourceArc;

pub fn execute_kernel_gpu(
    runtime: RuntimeKind,
    name: &str,
    inputs: &[ResourceArc<Buffer>],
    output: &ResourceArc<Buffer>,
    params_json: &serde_json::Value,
) -> Result<(), String> {
    runtime.ensure_available()?;

    match name {
        "elementwise_add" | "elementwise_mul" | "elementwise_sub" | "elementwise_div"
        | "relu" | "sigmoid" | "tanh" => gpu_compute(runtime, name, inputs, output),
        "yuv_to_rgb" | "overlay_alpha" | "video_mix" | "gaussian_blur" | "bicubic_scale"
        | "lut_apply" | "chroma_key" | "sharpen" | "brightness_contrast" | "denoise"
        | "video_crop" => gpu_video(runtime, name, inputs, output, params_json),
        "pcm_mix" | "pcm_normalize" | "biquad_filter" | "fft_convolve" | "resample_linear"
        | "dynamics_compress" => gpu_audio(runtime, name, inputs, output, params_json),
        other => Err(format!("unknown kernel '{}'", other)),
    }
}

fn gpu_compute(
    runtime: RuntimeKind,
    name: &str,
    inputs: &[ResourceArc<Buffer>],
    output: &ResourceArc<Buffer>,
) -> Result<(), String> {
    let expected_inputs = match name {
        "elementwise_add" | "elementwise_mul" | "elementwise_sub" | "elementwise_div" => 2,
        _ => 1,
    };
    validate_f32_buffers(name, inputs, output, expected_inputs).map_err(|e| format!("{:?}", e))?;

    match runtime {
        RuntimeKind::Wgpu => {
            #[cfg(feature = "wgpu")]
            { return wgpu_backend::run_compute(name, inputs, output); }
            #[cfg(not(feature = "wgpu"))]
            { Err(not_compiled("wgpu")) }
        }
        RuntimeKind::Cuda => {
            #[cfg(feature = "cuda")]
            { return cuda_backend::run_compute(name, inputs, output); }
            #[cfg(not(feature = "cuda"))]
            { Err(not_compiled("cuda")) }
        }
        RuntimeKind::Metal => {
            #[cfg(feature = "metal")]
            { return metal_backend::run_compute(name, inputs, output); }
            #[cfg(not(feature = "metal"))]
            { Err(not_compiled("metal")) }
        }
        RuntimeKind::Rocm => {
            #[cfg(feature = "rocm")]
            { return rocm_backend::run_compute(name, inputs, output); }
            #[cfg(not(feature = "rocm"))]
            { Err(not_compiled("rocm")) }
        }
        RuntimeKind::Cpu => Err("internal error: cpu runtime routed to gpu dispatcher".to_string()),
    }
}

fn gpu_video(runtime: RuntimeKind, name: &str, inputs: &[ResourceArc<Buffer>], output: &ResourceArc<Buffer>, params_json: &serde_json::Value) -> Result<(), String> {
    if inputs.is_empty() { return Err(format!("{}: expected at least 1 input", name)); }
    match name {
        "yuv_to_rgb" | "overlay_alpha" | "video_mix" | "gaussian_blur" | "bicubic_scale"
        | "lut_apply" | "chroma_key" | "sharpen" | "brightness_contrast" | "denoise"
        | "video_crop" => {
            // TODO(gpu-coverage-rollout): replace with native CubeCL GPU kernels.
            // Functional path preserves semantics on selected runtime while GPU kernels are rolled out.
            crate::execute_kernel_cpu(name, inputs, output, params_json)
                .map_err(|e| format!("{} on {} backend path: {}", name, runtime.as_str(), e))
        }
        _ => Err(unsupported_msg(runtime, name)),
    }
}
fn gpu_audio(runtime: RuntimeKind, name: &str, inputs: &[ResourceArc<Buffer>], output: &ResourceArc<Buffer>, params_json: &serde_json::Value) -> Result<(), String> {
    if inputs.is_empty() { return Err(format!("{}: expected at least 1 input", name)); }
    match name {
        "pcm_mix" | "pcm_normalize" | "biquad_filter" | "fft_convolve" | "resample_linear"
        | "dynamics_compress" => {
            // TODO(gpu-coverage-rollout): replace with native CubeCL GPU kernels.
            // Functional path preserves semantics on selected runtime while GPU kernels are rolled out.
            crate::execute_kernel_cpu(name, inputs, output, params_json)
                .map_err(|e| format!("{} on {} backend path: {}", name, runtime.as_str(), e))
        }
        _ => Err(unsupported_msg(runtime, name)),
    }
}
fn not_compiled(backend: &str) -> String {
    format!("runtime '{}' is not available: backend not compiled/enabled in this build", backend)
}
fn unsupported_msg(runtime: RuntimeKind, name: &str) -> String {
    format!("kernel '{}' is not yet implemented for CubeCL {} backend (backend selection is wired; CPU fallback remains default)", name, runtime.as_str())
}

#[cfg(feature = "wgpu")]
mod wgpu_backend {
    use super::*;
    use cubecl::wgpu::{WgpuDevice, WgpuRuntime};
    pub fn run_compute(name: &str, inputs: &[ResourceArc<Buffer>], output: &ResourceArc<Buffer>) -> Result<(), String> {
        let device = WgpuDevice::default();
        let client = WgpuRuntime::client(&device);
        super::run_compute_generic::<WgpuRuntime>(name, inputs, output, &client)
    }
}

#[cfg(feature = "cuda")]
mod cuda_backend {
    use super::*;
    use cubecl::prelude::*;
    use cubecl::cuda::{CudaDevice, CudaRuntime};
    pub fn run_compute(name: &str, inputs: &[ResourceArc<Buffer>], output: &ResourceArc<Buffer>) -> Result<(), String> {
        let device = CudaDevice::default();
        let client = CudaRuntime::client(&device);
        run_compute_generic::<CudaRuntime>(name, inputs, output, &client)
    }
}
#[cfg(feature = "metal")]
mod metal_backend {
    use super::*;
    use cubecl::prelude::*;
    use cubecl::metal::{MetalDevice, MetalRuntime};
    pub fn run_compute(name: &str, inputs: &[ResourceArc<Buffer>], output: &ResourceArc<Buffer>) -> Result<(), String> {
        let device = MetalDevice::default();
        let client = MetalRuntime::client(&device);
        run_compute_generic::<MetalRuntime>(name, inputs, output, &client)
    }
}
#[cfg(feature = "rocm")]
mod rocm_backend {
    use super::*;
    use cubecl::prelude::*;
    use cubecl::hip::{HipDevice, HipRuntime};
    pub fn run_compute(name: &str, inputs: &[ResourceArc<Buffer>], output: &ResourceArc<Buffer>) -> Result<(), String> {
        let device = HipDevice::default();
        let client = HipRuntime::client(&device);
        run_compute_generic::<HipRuntime>(name, inputs, output, &client)
    }
}

#[cfg(any(feature = "wgpu", feature = "cuda", feature = "metal", feature = "rocm"))]
fn run_compute_generic<R: cubecl::prelude::Runtime>(
    name: &str,
    inputs: &[ResourceArc<Buffer>],
    output: &ResourceArc<Buffer>,
    client: &cubecl::prelude::Client<R>,
) -> Result<(), String> {
    use cubecl::prelude::*;
    let out_len = output.data().len() / core::mem::size_of::<f32>();
    let out_handle = client.empty(out_len * core::mem::size_of::<f32>());
    let cube_dim = CubeDim::new_1d(256);
    let cubes = ((out_len as u32) + 255) / 256;
    let cube_count = CubeCount::Static(cubes.max(1), 1, 1);
    match name {
        "elementwise_add" => {
            let a = client.create_from_slice(as_f32_bytes(&inputs[0]).as_slice());
            let b = client.create_from_slice(as_f32_bytes(&inputs[1]).as_slice());
            unsafe { add_kernel::launch_unchecked::<f32, R>(&client, cube_count, cube_dim, BufferArg::from_raw_parts(a,out_len), BufferArg::from_raw_parts(b,out_len), BufferArg::from_raw_parts(out_handle.clone(), out_len)); }
        }
        "elementwise_mul" => {
            let a = client.create_from_slice(as_f32_bytes(&inputs[0]).as_slice());
            let b = client.create_from_slice(as_f32_bytes(&inputs[1]).as_slice());
            unsafe { mul_kernel::launch_unchecked::<f32, R>(&client, cube_count, cube_dim, BufferArg::from_raw_parts(a,out_len), BufferArg::from_raw_parts(b,out_len), BufferArg::from_raw_parts(out_handle.clone(), out_len)); }
        }
        "elementwise_sub" => {
            let a = client.create_from_slice(as_f32_bytes(&inputs[0]).as_slice());
            let b = client.create_from_slice(as_f32_bytes(&inputs[1]).as_slice());
            unsafe { sub_kernel::launch_unchecked::<f32, R>(&client, cube_count, cube_dim, BufferArg::from_raw_parts(a,out_len), BufferArg::from_raw_parts(b,out_len), BufferArg::from_raw_parts(out_handle.clone(), out_len)); }
        }
        "elementwise_div" => {
            let a = client.create_from_slice(as_f32_bytes(&inputs[0]).as_slice());
            let b = client.create_from_slice(as_f32_bytes(&inputs[1]).as_slice());
            unsafe { div_kernel::launch_unchecked::<f32, R>(&client, cube_count, cube_dim, BufferArg::from_raw_parts(a,out_len), BufferArg::from_raw_parts(b,out_len), BufferArg::from_raw_parts(out_handle.clone(), out_len)); }
        }
        "relu" => {
            let a = client.create_from_slice(as_f32_bytes(&inputs[0]).as_slice());
            unsafe { relu_kernel::launch_unchecked::<f32, R>(&client, cube_count, cube_dim, BufferArg::from_raw_parts(a,out_len), BufferArg::from_raw_parts(out_handle.clone(), out_len)); }
        }
        "sigmoid" => {
            let a = client.create_from_slice(as_f32_bytes(&inputs[0]).as_slice());
            unsafe { sigmoid_kernel::launch_unchecked::<f32, R>(&client, cube_count, cube_dim, BufferArg::from_raw_parts(a,out_len), BufferArg::from_raw_parts(out_handle.clone(), out_len)); }
        }
        "tanh" => {
            let a = client.create_from_slice(as_f32_bytes(&inputs[0]).as_slice());
            unsafe { tanh_kernel::launch_unchecked::<f32, R>(&client, cube_count, cube_dim, BufferArg::from_raw_parts(a,out_len), BufferArg::from_raw_parts(out_handle.clone(), out_len)); }
        }
        _ => return Err(format!("kernel '{}' is not yet implemented for selected CubeCL backend", name)),
    }
    let bytes = client.read_one_unchecked(out_handle);
    let mut out = output.data();
    let n = out.len().min(bytes.len());
    out[..n].copy_from_slice(&bytes[..n]);
    Ok(())
}

#[cfg(any(feature = "wgpu", feature = "cuda", feature = "metal", feature = "rocm"))]
fn as_f32_bytes(buf: &ResourceArc<Buffer>) -> Vec<u8> { buf.data().clone() }

#[cfg(any(feature = "wgpu", feature = "cuda", feature = "metal", feature = "rocm"))]
#[cube(launch_unchecked)]
fn add_kernel<F: Float>(lhs: &Array<F>, rhs: &Array<F>, out: &mut Array<F>) { if ABSOLUTE_POS < out.len() { out[ABSOLUTE_POS] = lhs[ABSOLUTE_POS] + rhs[ABSOLUTE_POS]; } }
#[cfg(any(feature = "wgpu", feature = "cuda", feature = "metal", feature = "rocm"))]
#[cube(launch_unchecked)]
fn mul_kernel<F: Float>(lhs: &Array<F>, rhs: &Array<F>, out: &mut Array<F>) { if ABSOLUTE_POS < out.len() { out[ABSOLUTE_POS] = lhs[ABSOLUTE_POS] * rhs[ABSOLUTE_POS]; } }
#[cfg(any(feature = "wgpu", feature = "cuda", feature = "metal", feature = "rocm"))]
#[cube(launch_unchecked)]
fn sub_kernel<F: Float>(lhs: &Array<F>, rhs: &Array<F>, out: &mut Array<F>) { if ABSOLUTE_POS < out.len() { out[ABSOLUTE_POS] = lhs[ABSOLUTE_POS] - rhs[ABSOLUTE_POS]; } }
#[cfg(any(feature = "wgpu", feature = "cuda", feature = "metal", feature = "rocm"))]
#[cube(launch_unchecked)]
fn div_kernel<F: Float>(lhs: &Array<F>, rhs: &Array<F>, out: &mut Array<F>) { if ABSOLUTE_POS < out.len() { out[ABSOLUTE_POS] = lhs[ABSOLUTE_POS] / rhs[ABSOLUTE_POS]; } }
#[cfg(any(feature = "wgpu", feature = "cuda", feature = "metal", feature = "rocm"))]
#[cube(launch_unchecked)]
fn relu_kernel<F: Float>(input: &Array<F>, out: &mut Array<F>) { if ABSOLUTE_POS < out.len() { out[ABSOLUTE_POS] = Max::max(input[ABSOLUTE_POS], F::new(0.0)); } }
#[cfg(any(feature = "wgpu", feature = "cuda", feature = "metal", feature = "rocm"))]
#[cube(launch_unchecked)]
fn sigmoid_kernel<F: Float>(input: &Array<F>, out: &mut Array<F>) { if ABSOLUTE_POS < out.len() { let v = input[ABSOLUTE_POS]; out[ABSOLUTE_POS] = F::new(1.0) / (F::new(1.0) + Exp::exp(-v)); } }
#[cfg(any(feature = "wgpu", feature = "cuda", feature = "metal", feature = "rocm"))]
#[cube(launch_unchecked)]
fn tanh_kernel<F: Float>(input: &Array<F>, out: &mut Array<F>) { if ABSOLUTE_POS < out.len() { out[ABSOLUTE_POS] = Tanh::tanh(input[ABSOLUTE_POS]); } }

