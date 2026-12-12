use std::ffi::{CStr, c_char, c_void};
use std::ptr::NonNull;
use std::sync::OnceLock;

unsafe extern "C" {
    fn dlopen(filename: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

struct Library(NonNull<c_void>);

// SAFETY: the dynamic loader accepts handles across threads. These handles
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
        .get_or_init(|| Library::open(CUDA_LIBRARY))
        .as_ref()
        .ok_or(303)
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

// Temporary interoperability for dynamic cudart lookup and the TU117
// ggml-cuda build's directly imported VMM symbols. Returned tables and
// function pointers belong to the installed driver, including their calls.
cuda_forward!(cuDeviceGetAttribute(value: *mut i32, attribute: i32, device: i32) -> i32);
cuda_forward!(cuMemAddressReserve(
    address: *mut u64, size: usize, alignment: usize, hint: u64, flags: u64,
) -> i32);
cuda_forward!(cuMemAddressFree(address: u64, size: usize) -> i32);
cuda_forward!(cuMemCreate(handle: *mut u64, size: usize, props: *const c_void, flags: u64) -> i32);
cuda_forward!(cuMemRelease(handle: u64) -> i32);
cuda_forward!(cuMemMap(address: u64, size: usize, offset: usize, handle: u64, flags: u64) -> i32);
cuda_forward!(cuMemUnmap(address: u64, size: usize) -> i32);
cuda_forward!(cuMemSetAccess(address: u64, size: usize, desc: *const c_void, count: usize) -> i32);
cuda_forward!(cuMemGetAllocationGranularity(
    granularity: *mut usize, props: *const c_void, option: i32,
) -> i32);
cuda_forward!(cuGetProcAddress(
    symbol: *const c_char, function: *mut Handle, version: i32, flags: u64,
) -> i32);
cuda_forward!(cuGetProcAddress_v2(
    symbol: *const c_char, function: *mut Handle, version: i32, flags: u64, status: *mut i32,
) -> i32);
cuda_forward!(cuGetExportTable(table: *mut *const c_void, id: *const c_void) -> i32);
