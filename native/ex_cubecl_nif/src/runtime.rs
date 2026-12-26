//! Runtime/backend selection for ExCubecl.
//!
//! CPU fallback is the default runtime. CubeCL GPU backends are available only
//! when compiled with the corresponding Cargo feature and supported at runtime.

use parking_lot::RwLock;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeKind {
    Cpu,
    Wgpu,
    Cuda,
    Metal,
    Rocm,
}

impl RuntimeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            RuntimeKind::Cpu => "cpu",
            RuntimeKind::Wgpu => "wgpu",
            RuntimeKind::Cuda => "cuda",
            RuntimeKind::Metal => "metal",
            RuntimeKind::Rocm => "rocm",
        }
    }

    pub fn from_str(name: &str) -> Result<Self, String> {
        match name.to_ascii_lowercase().as_str() {
            "cpu" => Ok(RuntimeKind::Cpu),
            "wgpu" => Ok(RuntimeKind::Wgpu),
            "cuda" => Ok(RuntimeKind::Cuda),
            "metal" => Ok(RuntimeKind::Metal),
            "rocm" => Ok(RuntimeKind::Rocm),
            other => Err(format!(
                "unknown runtime '{}': expected one of cpu, wgpu, cuda, metal, rocm",
                other
            )),
        }
    }

    pub fn is_compiled(self) -> bool {
        match self {
            RuntimeKind::Cpu => true,
            RuntimeKind::Wgpu => cfg!(feature = "wgpu"),
            RuntimeKind::Cuda => cfg!(feature = "cuda"),
            RuntimeKind::Metal => cfg!(feature = "metal"),
            RuntimeKind::Rocm => cfg!(feature = "rocm"),
        }
    }

    pub fn ensure_available(self) -> Result<Self, String> {
        if !self.is_compiled() {
            return Err(format!(
                "runtime '{}' is not available: backend not compiled/enabled in this build",
                self.as_str()
            ));
        }
        // Compiled backends may still be unavailable at runtime (missing device/driver).
        // Probe hook: currently validated by backend-specific initialization at use time;
        // selection returns clear errors from kernel/runtime operations when unavailable.
        Ok(self)
    }
}

static ACTIVE_RUNTIME: LazyLock<RwLock<RuntimeKind>> = LazyLock::new(|| RwLock::new(RuntimeKind::Cpu));

pub fn default_runtime() -> RuntimeKind {
    RuntimeKind::Cpu
}

pub fn active_runtime() -> RuntimeKind {
    *ACTIVE_RUNTIME.read()
}

pub fn set_active_runtime(runtime: RuntimeKind) -> Result<RuntimeKind, String> {
    runtime.ensure_available()?;
    *ACTIVE_RUNTIME.write() = runtime;
    Ok(runtime)
}

pub fn select_runtime(name: &str) -> Result<RuntimeKind, String> {
    let runtime = RuntimeKind::from_str(name)?;
    set_active_runtime(runtime)
}

pub fn runtime_status() -> RuntimeStatus {
    let active = active_runtime();
    RuntimeStatus {
        active,
        cpu_compiled: RuntimeKind::Cpu.is_compiled(),
        wgpu_compiled: RuntimeKind::Wgpu.is_compiled(),
        cuda_compiled: RuntimeKind::Cuda.is_compiled(),
        metal_compiled: RuntimeKind::Metal.is_compiled(),
        rocm_compiled: RuntimeKind::Rocm.is_compiled(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeStatus {
    pub active: RuntimeKind,
    pub cpu_compiled: bool,
    pub wgpu_compiled: bool,
    pub cuda_compiled: bool,
    pub metal_compiled: bool,
    pub rocm_compiled: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_runtime_is_cpu() {
        assert_eq!(default_runtime(), RuntimeKind::Cpu);
    }

    #[test]
    fn cpu_runtime_is_compiled() {
        assert!(RuntimeKind::Cpu.is_compiled());
        assert_eq!(RuntimeKind::Cpu.ensure_available().unwrap(), RuntimeKind::Cpu);
    }

    #[test]
    fn unknown_runtime_errors() {
        let err = RuntimeKind::from_str("vulkanish").unwrap_err();
        assert!(err.contains("unknown runtime"));
    }

    #[test]
    fn unavailable_backend_errors_when_not_compiled() {
        // In default test build only cpu is enabled.
        let err = RuntimeKind::Wgpu.ensure_available().unwrap_err();
        assert!(err.contains("not available"));
        assert!(err.contains("wgpu"));
    }

    #[test]
    fn select_cpu_runtime_succeeds() {
        let selected = select_runtime("cpu").unwrap();
        assert_eq!(selected, RuntimeKind::Cpu);
        assert_eq!(active_runtime(), RuntimeKind::Cpu);
    }
}
