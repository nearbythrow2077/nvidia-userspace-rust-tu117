//! Optional CUDA context/module and Vulkan ICD entry points backed by the
//! installed NVIDIA libraries. Handles and returned function pointers retain
//! their vendor ABI and lifetime rules.

use std::ffi::{CStr, c_char, c_void};
use std::ptr::NonNull;
use std::sync::OnceLock;

unsafe extern "C" {
    fn dlopen(filename: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

struct Library(NonNull<c_void>);

// SAFETY: the dynamic loader accepts handles across threads. These two handles
// stay open for the process lifetime so returned pointers remain valid.
unsafe impl Send for Library {}
unsafe impl Sync for Library {}

impl Library {
    fn open(name: &CStr) -> Option<Self> {
        const RTLD_NOW: i32 = 2; // RTLD_LOCAL is zero on Linux.
        // SAFETY: name is NUL terminated and the handle is checked for null.
        NonNull::new(unsafe { dlopen(name.as_ptr(), RTLD_NOW) }).map(Self)
    }

    fn symbol(&self, name: &CStr) -> *mut c_void {
        // SAFETY: the handle remains open and name is NUL terminated.
        unsafe { dlsym(self.0.as_ptr(), name.as_ptr()) }
    }
}

// CUDA_ERROR_SHARED_OBJECT_INIT_FAILED and CUDA_ERROR_SHARED_OBJECT_SYMBOL_NOT_FOUND.
fn cuda_library() -> Result<&'static Library, i32> {
    static LIBRARY: OnceLock<Option<Library>> = OnceLock::new();
    LIBRARY
        .get_or_init(|| Library::open(c"libcuda.so.1"))
        .as_ref()
        .ok_or(303)
}

fn vulkan_library() -> Result<&'static Library, i32> {
    static LIBRARY: OnceLock<Option<Library>> = OnceLock::new();
    LIBRARY
        .get_or_init(|| Library::open(c"libGLX_nvidia.so.0"))
        .as_ref()
        .ok_or(-9) // VK_ERROR_INCOMPATIBLE_DRIVER
}

macro_rules! forward {
    ($library:ident, $on_error:expr, $missing:expr, $abi:literal,
        $name:ident($($arg:ident: $ty:ty),* $(,)?) -> $result:ty) => {
        /// Forward to the corresponding installed NVIDIA entry point.
        ///
        /// # Safety
        /// All arguments and handle lifetimes must meet the vendor API contract.
        #[unsafe(no_mangle)]
        pub unsafe extern $abi fn $name($($arg: $ty),*) -> $result {
            type Entry = unsafe extern $abi fn($($ty),*) -> $result;
            static ENTRY: OnceLock<Result<Entry, i32>> = OnceLock::new();
            match ENTRY.get_or_init(|| {
                let library = $library()?;
                let symbol = library.symbol(c_str!(stringify!($name)));
                if symbol.is_null() || symbol.cast_const() == $name as *const c_void {
                    return Err($missing);
                }
                // SAFETY: each declaration below matches the named NVIDIA C ABI.
                Ok(unsafe { std::mem::transmute::<*mut c_void, Entry>(symbol) })
            }) {
                // SAFETY: the caller provides the arguments required by this ABI.
                Ok(entry) => unsafe { entry($($arg),*) },
                Err(error) => $on_error(*error),
            }
        }
    };
}

macro_rules! c_str {
    ($name:expr) => {
        CStr::from_bytes_with_nul(concat!($name, "\0").as_bytes())
            .expect("entry names are NUL-terminated identifiers")
    };
}

macro_rules! cuda_forward {
    ($($signature:tt)*) => {
        forward!(cuda_library, std::convert::identity, 302, "C", $($signature)*);
    };
}

type Handle = *mut c_void;
type JitOptions = *mut i32;
type JitValues = *mut *mut c_void;

cuda_forward!(cuInit(flags: u32) -> i32);
cuda_forward!(cuDeviceGet(device: *mut i32, ordinal: i32) -> i32);
cuda_forward!(cuCtxCreate_v2(context: *mut Handle, flags: u32, device: i32) -> i32);
cuda_forward!(cuCtxDestroy_v2(context: Handle) -> i32);
cuda_forward!(cuModuleLoadDataEx(
    module: *mut Handle, image: *const c_void, count: u32, options: JitOptions, values: JitValues,
) -> i32);
cuda_forward!(cuModuleGetFunction(function: *mut Handle, module: Handle, name: *const c_char) -> i32);
cuda_forward!(cuModuleUnload(module: Handle) -> i32);
cuda_forward!(cuLinkCreate_v2(
    count: u32, options: JitOptions, values: JitValues, state: *mut Handle,
) -> i32);
cuda_forward!(cuLinkAddData_v2(
    state: Handle, kind: i32, data: *mut c_void, size: usize, name: *const c_char,
    count: u32, options: JitOptions, values: JitValues,
) -> i32);
cuda_forward!(cuLinkComplete(state: Handle, image: *mut *mut c_void, size: *mut usize) -> i32);
cuda_forward!(cuLinkDestroy(state: Handle) -> i32);

type VkFunction = Option<unsafe extern "system" fn()>;

forward!(vulkan_library, |_| None, -9, "system",
    vk_icdGetInstanceProcAddr(instance: Handle, name: *const c_char) -> VkFunction);
forward!(vulkan_library, |_| None, -9, "system",
    vk_icdGetPhysicalDeviceProcAddr(instance: Handle, name: *const c_char) -> VkFunction);
forward!(vulkan_library, std::convert::identity, -9, "system",
    vk_icdNegotiateLoaderICDInterfaceVersion(version: *mut u32) -> i32);
