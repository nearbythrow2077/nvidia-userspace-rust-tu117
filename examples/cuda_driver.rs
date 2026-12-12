//! Minimal native Driver API target. Build with tools/build_cuda.sh.
//! Include only CUDA modules so NVML and vendor forwarding stay out of the ABI.
#[path = "../src/cuda.rs"]
pub mod cuda;
