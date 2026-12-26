# GPU Runtime Specification

## Purpose

Defines how ExCubecl selects a compute runtime/backend and reports device availability across CPU fallback and CubeCL GPU backends.

## Requirements

### Requirement: CPU fallback is the default runtime
The system SHALL use the CPU fallback runtime by default when no GPU backend is explicitly selected for use.

#### Scenario: Default runtime with no explicit GPU backend selection
- **WHEN** a caller uses ExCubecl without selecting a GPU backend
- **THEN** the system executes supported operations using the CPU fallback runtime

### Requirement: Supported CubeCL GPU backends can be enabled
The system SHALL support CubeCL 0.11.3 GPU backend integration for `wgpu`, `cuda`, `metal`, and `rocm` when the corresponding backend is built/enabled and available on the running platform.

#### Scenario: Supported GPU backend is selected
- **WHEN** a caller selects a supported GPU backend that is built/enabled and available
- **THEN** the system uses that CubeCL backend for runtime operations that support GPU execution

#### Scenario: Selected GPU backend is unavailable
- **WHEN** a caller selects a GPU backend that is not built/enabled or not available
- **THEN** the system returns a clear error describing the unavailable backend

### Requirement: Device information reports active runtime
The system SHALL report device information that identifies the active runtime/backend and includes device capability metadata.

#### Scenario: Caller requests device information
- **WHEN** a caller requests device information
- **THEN** the system returns a successful response containing the active runtime/backend identity and capability fields

### Requirement: Device count reports available devices
The system SHALL report the number of available compute devices for the active runtime selection.

#### Scenario: Caller requests device count
- **WHEN** a caller requests device count
- **THEN** the system returns a non-negative integer device count for the active runtime selection
