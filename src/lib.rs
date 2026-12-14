//! Selected userspace NVIDIA driver functions reconstructed from release 595.99.02.
//!
//! This library is deliberately named separately from the NVIDIA libraries. It
//! provides only its listed exports, not a complete graphics or compute driver.
//! Evidence and differential validators accompany each reconstructed component.

pub mod cubin;
pub mod cuda;
pub mod cuda_context;
#[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
mod cuda_driver;
pub mod linux_backend;
pub mod nvenc;
pub mod nvml;
pub mod nvml_architecture;
pub mod nvml_clock;
pub mod nvml_device;
pub mod nvml_memory;
pub mod nvml_performance;
pub mod nvml_temperature;
pub mod nvml_utilization;
pub mod opticalflow;
pub mod process_name;
pub mod ptx;
mod rm_backend;
mod rm_retry;
pub mod tls;
pub mod tu117_push;
#[cfg(feature = "vendor-interop")]
pub mod vendor;

/// Return a typed validation error without changing the order of ABI checks.
fn reject_if<E>(invalid: bool, error: E) -> Result<(), E> {
    if invalid { Err(error) } else { Ok(()) }
}
