//! Optional CUDA context/module and Vulkan ICD entry points backed by the
//! installed NVIDIA libraries. Handles and returned function pointers retain
//! their vendor ABI and lifetime rules.

#[cfg(not(feature = "driver-abi"))]
const CUDA_LIBRARY: &CStr = c"libcuda.so.1";
// A scratch libcuda.so.1 must avoid resolving its own SONAME.
#[cfg(feature = "driver-abi")]
const CUDA_LIBRARY: &CStr = c"/usr/lib/x86_64-linux-gnu/libcuda.so.595.112.07";
include!("vendor_cuda.rs");

fn vulkan_library() -> Result<&'static Library, i32> {
    static LIBRARY: OnceLock<Option<Library>> = OnceLock::new();
    LIBRARY
        .get_or_init(|| Library::open(c"libGLX_nvidia.so.0"))
        .as_ref()
        .ok_or(-9) // VK_ERROR_INCOMPATIBLE_DRIVER
}

type VkFunction = Option<unsafe extern "system" fn()>;

forward!(vulkan_library, |_| None, -9, "system",
    vk_icdGetInstanceProcAddr(instance: Handle, name: *const c_char) -> VkFunction);
forward!(vulkan_library, |_| None, -9, "system",
    vk_icdGetPhysicalDeviceProcAddr(instance: Handle, name: *const c_char) -> VkFunction);
forward!(vulkan_library, std::convert::identity, -9, "system",
    vk_icdNegotiateLoaderICDInterfaceVersion(version: *mut u32) -> i32);
