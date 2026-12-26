# Kernel Execution Specification

## Purpose

Defines named kernel execution, asynchronous command handling, and pipeline execution behavior for ExCubecl runtimes.

## Requirements

### Requirement: Kernel catalog is discoverable
The system SHALL expose the list of supported kernel names.

#### Scenario: Caller requests available kernels
- **WHEN** a caller requests the kernel list
- **THEN** the system returns the supported kernel names for the current build/runtime

### Requirement: Supported kernels execute on the active runtime
The system SHALL execute a supported named kernel using the active runtime and write the result to the caller-provided output buffer.

#### Scenario: Caller runs a supported kernel
- **WHEN** a caller invokes a supported kernel with valid inputs, output buffer, and parameters
- **THEN** the system executes the kernel on the active runtime and reports successful completion

#### Scenario: Caller runs an unknown kernel
- **WHEN** a caller invokes a kernel name that is not supported
- **THEN** the system returns an unknown-kernel error

#### Scenario: Kernel is unsupported for selected backend
- **WHEN** a caller invokes a kernel that is not available for the selected runtime/backend
- **THEN** the system returns a clear unsupported-operation error

### Requirement: Pipelines execute ordered kernel steps
The system SHALL execute pipeline steps in order and stop with an error when a step fails.

#### Scenario: Caller runs a valid pipeline
- **WHEN** a caller runs a pipeline containing valid kernel steps
- **THEN** the system executes steps in order and returns completion results for the pipeline run

#### Scenario: Pipeline contains an invalid step
- **WHEN** a caller runs a pipeline containing an unknown kernel or invalid step configuration
- **THEN** the system returns an error identifying the failing step

### Requirement: Async command status can be observed
The system SHALL allow callers to submit supported asynchronous commands, poll their status, and wait for completion.

#### Scenario: Caller waits for a submitted command
- **WHEN** a caller submits a command and waits for its result
- **THEN** the system reports completion or a failure status for that command
