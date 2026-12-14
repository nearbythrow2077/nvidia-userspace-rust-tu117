//! Scoped lookup for the ABI versions implemented in this build.
//! Never return a function with a different parameter layout.
use super::*;
use crate::cuda::{cuDriverGetVersion, cuGetErrorName, cuGetErrorString};
use std::ffi::{CStr, c_char};

const NOT_FOUND: i32 = 1;
const VERSION_UNAVAILABLE: i32 = 2;

fn resolve(name: &[u8], version: i32, flags: u64) -> Result<*mut c_void> {
    let version = if version < 0 {
        crate::cuda::DRIVER_INTERFACE_VERSION
    } else {
        version
    };
    // A device-only rectangle copy cannot satisfy callers needing host fallback.
    if name == b"cuMemcpy2DAsync"
        && std::env::var_os("NVIDIA_USERSPACE_RE_DEVICE_2D").as_deref()
            != Some(std::ffi::OsStr::new("1"))
    {
        return Err(NOT_FOUND);
    }
    // APIs touching the default stream have distinct per-thread variants.
    let legacy_stream = flags & 2 == 0;
    // Match byte strings directly, including the historical upper bounds.
    macro_rules! procedures {
        ($($symbol:literal $(if $guard:expr)? => $range:expr, $entry:path $(, $available:expr)?;)+) => {
            match name {
                $($symbol $(if $guard)? => {
                    if ($range).contains(&version) $(&& $available)? { Ok($entry as *mut c_void) }
                    else { Err(VERSION_UNAVAILABLE) }
                },)+
                _ => Err(NOT_FOUND),
            }
        };
    }
    procedures! {
        b"cuCtxCreate" => 3020..=11039, cuCtxCreate_v2;
        b"cuCtxDestroy" => 4000.., cuCtxDestroy_v2;
        b"cuCtxGetCurrent" => 4000.., cuCtxGetCurrent;
        b"cuCtxGetDevice" if version <= 12999 => 2000..=12999, cuCtxGetDevice;
        b"cuCtxGetId" => 12000.., cuCtxGetId;
        b"cuCtxPopCurrent" => 4000.., cuCtxPopCurrent_v2;
        b"cuCtxPushCurrent" => 4000.., cuCtxPushCurrent_v2;
        b"cuCtxSetCurrent" => 4000.., cuCtxSetCurrent;
        b"cuCtxSynchronize" => 2000..=12999, cuCtxSynchronize;
        b"cuDeviceGet" => 2000.., cuDeviceGet;
        b"cuDeviceGetAttribute" => 2000.., device::cuDeviceGetAttribute;
        b"cuDeviceGetCount" => 2000.., cuDeviceGetCount;
        b"cuDeviceGetName" => 2000.., device::cuDeviceGetName;
        b"cuDeviceGetPCIBusId" => 4010.., device::cuDeviceGetPCIBusId;
        b"cuDeviceGetUuid" if version <= 11039 => 9020..=11039, device::cuDeviceGetUuid;
        b"cuDeviceGetUuid" => 11040.., device::cuDeviceGetUuid_v2;
        b"cuDevicePrimaryCtxRelease" if version <= 10999 => 7000..=10999, cuDevicePrimaryCtxRelease;
        b"cuDevicePrimaryCtxRelease" => 11000.., cuDevicePrimaryCtxRelease_v2;
        b"cuDevicePrimaryCtxRetain" => 7000.., cuDevicePrimaryCtxRetain;
        b"cuDeviceTotalMem" => 3020.., device::cuDeviceTotalMem_v2;
        b"cuDriverGetVersion" => 2020.., cuDriverGetVersion;
        b"cuEventCreate" => 2000.., streams::cuEventCreate;
        b"cuEventDestroy" => 4000.., streams::cuEventDestroy_v2;
        b"cuEventQuery" => 2000.., streams::cuEventQuery;
        b"cuEventRecord" => 2000.., streams::cuEventRecord, legacy_stream;
        b"cuEventSynchronize" => 2000.., streams::cuEventSynchronize;
        b"cuFuncGetAttribute" => 2020.., module::cuFuncGetAttribute;
        b"cuFuncSetAttribute" => 9000.., module::cuFuncSetAttribute;
        b"cuGetErrorName" => 6000.., cuGetErrorName;
        b"cuGetErrorString" => 6000.., cuGetErrorString;
        b"cuGetExportTable" => 3000.., tables::cuGetExportTable;
        b"cuGetProcAddress" if version < 12000 => 11030..=11999, cuGetProcAddress;
        b"cuGetProcAddress" => 12000.., cuGetProcAddress_v2;
        b"cuInit" => 2000.., cuInit;
        b"cuLaunchKernel" => 4000.., module::cuLaunchKernel, legacy_stream;
        b"cuLibraryGetModule" => 12000.., module::cuLibraryGetModule;
        b"cuLibraryLoadData" => 12000.., module::cuLibraryLoadData;
        b"cuLibraryUnload" => 12000.., module::cuLibraryUnload;
        b"cuMemAddressFree" => 10020.., vmm::cuMemAddressFree;
        b"cuMemAddressReserve" => 10020.., vmm::cuMemAddressReserve;
        b"cuMemAlloc" => 3020.., cuMemAlloc_v2;
        b"cuMemCreate" => 10020.., vmm::cuMemCreate;
        b"cuMemFree" => 3020.., cuMemFree_v2;
        b"cuMemFreeHost" => 2000.., cuMemFreeHost;
        b"cuMemGetAllocationGranularity" => 10020.., vmm::cuMemGetAllocationGranularity;
        b"cuMemGetInfo" => 3020.., streams::cuMemGetInfo_v2;
        b"cuMemHostAlloc" => 2020.., cuMemHostAlloc;
        b"cuMemHostGetDevicePointer" => 3020.., cuMemHostGetDevicePointer_v2;
        b"cuMemMap" => 10020.., vmm::cuMemMap;
        b"cuMemRelease" => 10020.., vmm::cuMemRelease;
        b"cuMemSetAccess" => 10020.., vmm::cuMemSetAccess;
        b"cuMemUnmap" => 10020.., vmm::cuMemUnmap;
        b"cuMemcpy2DAsync" => 3020.., pitched::cuMemcpy2DAsync_v2, legacy_stream;
        b"cuMemcpyDtoD" => 3020.., cuMemcpyDtoD_v2, legacy_stream;
        b"cuMemcpyDtoDAsync" => 3020.., streams::cuMemcpyDtoDAsync_v2, legacy_stream;
        b"cuMemcpyDtoH" => 3020.., cuMemcpyDtoH_v2, legacy_stream;
        b"cuMemcpyDtoHAsync" => 3020.., streams::cuMemcpyDtoHAsync_v2, legacy_stream;
        b"cuMemcpyHtoD" => 3020.., cuMemcpyHtoD_v2, legacy_stream;
        b"cuMemcpyHtoDAsync" => 3020.., streams::cuMemcpyHtoDAsync_v2, legacy_stream;
        b"cuMemsetD8" => 3020.., cuMemsetD8_v2, legacy_stream;
        b"cuMemsetD8Async" => 3020.., streams::cuMemsetD8Async, legacy_stream;
        b"cuModuleGetFunction" => 2000.., module::cuModuleGetFunction;
        b"cuModuleGetGlobal" => 3020.., module::cuModuleGetGlobal_v2;
        b"cuModuleGetLoadingMode" => 11070.., module::cuModuleGetLoadingMode;
        b"cuModuleLoad" => 2000.., module::cuModuleLoad;
        b"cuModuleUnload" => 2000.., module::cuModuleUnload;
        b"cuOccupancyMaxActiveBlocksPerMultiprocessor" => 6050.., module::cuOccupancyMaxActiveBlocksPerMultiprocessor;
        b"cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags" => 7000.., module::cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags;
        b"cuStreamCreate" => 2000.., streams::cuStreamCreate;
        b"cuStreamDestroy" => 4000.., streams::cuStreamDestroy_v2;
        b"cuStreamGetFlags" => 5050.., streams::cuStreamGetFlags, legacy_stream;
        b"cuStreamGetId" => 12000.., streams::cuStreamGetId, legacy_stream;
        b"cuStreamQuery" => 2000.., streams::cuStreamQuery, legacy_stream;
        b"cuStreamSynchronize" => 2000.., streams::cuStreamSynchronize, legacy_stream;
        b"cuStreamWaitEvent" => 3020.., streams::cuStreamWaitEvent, legacy_stream;
    }
}

unsafe fn lookup(
    name: *const c_char,
    out: *mut *mut c_void,
    version: i32,
    flags: u64,
    query: Option<*mut i32>,
) -> i32 {
    if name.is_null()
        || out.is_null()
        || version > crate::cuda::DRIVER_INTERFACE_VERSION
        || flags > 3
    {
        return INVALID;
    }
    // SAFETY: both CUDA lookup ABIs require a NUL-terminated symbol name.
    let name = unsafe { CStr::from_ptr(name) };
    let (target, status) = match resolve(name.to_bytes(), version, flags) {
        Ok(p) => (p, 0),
        Err(_) if query.is_none() => return 500,
        Err(code) => (std::ptr::null_mut(), code),
    };
    // SAFETY: output slots are caller-provided and checked for null. The
    // second ABI supports a null query pointer while still clearing out.
    unsafe {
        out.write(target);
        if let Some(slot) = query
            && !slot.is_null()
        {
            slot.write(status);
        }
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuGetProcAddress(
    name: *const c_char,
    out: *mut *mut c_void,
    version: i32,
    flags: u64,
) -> i32 {
    // SAFETY: forward the original four-argument ABI contract.
    unsafe { lookup(name, out, version, flags, None) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuGetProcAddress_v2(
    name: *const c_char,
    out: *mut *mut c_void,
    version: i32,
    flags: u64,
    query: *mut i32,
) -> i32 {
    // SAFETY: forward the original five-argument ABI contract.
    unsafe { lookup(name, out, version, flags, Some(query)) }
}
