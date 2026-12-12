//! Isolated Driver API target. Build with tools/build_cuda.sh.
//! Include only CUDA modules to keep the ABI independent of NVML.
#[path = "../src/cuda.rs"]
pub mod cuda;

#[cfg(feature = "vendor-interop")]
pub mod vendor {
    // Looking up our own SONAME would resolve back into this library.
    const CUDA_LIBRARY: &CStr = c"/usr/lib/x86_64-linux-gnu/libcuda.so.595.112.07";
    include!("../src/vendor_cuda.rs");
}
