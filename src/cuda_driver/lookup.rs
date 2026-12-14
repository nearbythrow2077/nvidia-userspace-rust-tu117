//! Scoped lookup for the ABI versions implemented in this build.
//! Never return a function with a different parameter layout.
use super::*;
use crate::cuda::{cuDriverGetVersion, cuGetErrorName, cuGetErrorString};
use std::ffi::{CStr, c_char};

const NOT_FOUND: i32 = 1;
const VERSION_UNAVAILABLE: i32 = 2;

fn resolve(name: &[u8], version: i32, flags: u64) -> Result<*mut c_void> {
    let version = if version < 0 { 13020 } else { version };
    let (min, max, ptr) = match name {
        // The pitched copy engine currently accepts device rectangles only.
        // Let applications that require host/array fallback keep seeing this
        // runtime capability as absent. Direct SDK calls can use the export.
        b"cuMemcpy2DAsync"
            if std::env::var_os("NVIDIA_USERSPACE_RE_DEVICE_2D").as_deref()
                != Some(std::ffi::OsStr::new("1")) =>
        {
            return Err(NOT_FOUND);
        }
        b"cuStreamGetId" if flags & 2 != 0 => return Err(VERSION_UNAVAILABLE),
        b"cuStreamGetId" => (12000, 13020, streams::cuStreamGetId as *mut c_void),
        b"cuCtxGetId" => (12000, 13020, cuCtxGetId as *mut c_void),
        b"cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags" => (
            7000,
            13020,
            module::cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags as *mut c_void,
        ),
        b"cuOccupancyMaxActiveBlocksPerMultiprocessor" => (
            6050,
            13020,
            module::cuOccupancyMaxActiveBlocksPerMultiprocessor as *mut c_void,
        ),
        b"cuModuleGetGlobal" => (3020, 13020, module::cuModuleGetGlobal_v2 as *mut c_void),
        b"cuFuncSetAttribute" => (9000, 13020, module::cuFuncSetAttribute as *mut c_void),
        b"cuMemGetAllocationGranularity" => (
            10020,
            13020,
            vmm::cuMemGetAllocationGranularity as *mut c_void,
        ),
        b"cuMemAddressReserve" => (10020, 13020, vmm::cuMemAddressReserve as *mut c_void),
        b"cuMemAddressFree" => (10020, 13020, vmm::cuMemAddressFree as *mut c_void),
        b"cuMemCreate" => (10020, 13020, vmm::cuMemCreate as *mut c_void),
        b"cuMemRelease" => (10020, 13020, vmm::cuMemRelease as *mut c_void),
        b"cuMemMap" => (10020, 13020, vmm::cuMemMap as *mut c_void),
        b"cuMemUnmap" => (10020, 13020, vmm::cuMemUnmap as *mut c_void),
        b"cuMemSetAccess" => (10020, 13020, vmm::cuMemSetAccess as *mut c_void),
        b"cuDeviceGetPCIBusId" => (4010, 13020, device::cuDeviceGetPCIBusId as *mut c_void),
        b"cuStreamGetFlags"
        | b"cuStreamQuery"
        | b"cuStreamSynchronize"
        | b"cuStreamWaitEvent"
        | b"cuEventRecord"
        | b"cuMemcpyHtoDAsync"
        | b"cuMemcpyDtoHAsync"
        | b"cuMemcpy2DAsync"
        | b"cuMemcpyDtoDAsync"
        | b"cuMemsetD8Async"
            if flags & 2 != 0 =>
        {
            return Err(VERSION_UNAVAILABLE);
        }
        b"cuMemGetInfo" => (3020, 13020, streams::cuMemGetInfo_v2 as *mut c_void),
        b"cuStreamCreate" => (2000, 13020, streams::cuStreamCreate as *mut c_void),
        b"cuStreamGetFlags" => (5050, 13020, streams::cuStreamGetFlags as *mut c_void),
        b"cuStreamQuery" => (2000, 13020, streams::cuStreamQuery as *mut c_void),
        b"cuStreamWaitEvent" => (3020, 13020, streams::cuStreamWaitEvent as *mut c_void),
        b"cuStreamSynchronize" => (2000, 13020, streams::cuStreamSynchronize as *mut c_void),
        b"cuStreamDestroy" => (4000, 13020, streams::cuStreamDestroy_v2 as *mut c_void),
        b"cuEventCreate" => (2000, 13020, streams::cuEventCreate as *mut c_void),
        b"cuEventDestroy" => (4000, 13020, streams::cuEventDestroy_v2 as *mut c_void),
        b"cuEventRecord" => (2000, 13020, streams::cuEventRecord as *mut c_void),
        b"cuEventQuery" => (2000, 13020, streams::cuEventQuery as *mut c_void),
        b"cuEventSynchronize" => (2000, 13020, streams::cuEventSynchronize as *mut c_void),
        b"cuMemcpyHtoDAsync" => (3020, 13020, streams::cuMemcpyHtoDAsync_v2 as *mut c_void),
        b"cuMemcpyDtoHAsync" => (3020, 13020, streams::cuMemcpyDtoHAsync_v2 as *mut c_void),
        b"cuMemcpy2DAsync" => (3020, 13020, pitched::cuMemcpy2DAsync_v2 as *mut c_void),
        b"cuMemcpyDtoDAsync" => (3020, 13020, streams::cuMemcpyDtoDAsync_v2 as *mut c_void),
        b"cuMemsetD8Async" => (3020, 13020, streams::cuMemsetD8Async as *mut c_void),
        b"cuLibraryLoadData" => (12000, 13020, module::cuLibraryLoadData as *mut c_void),
        b"cuLibraryGetModule" => (12000, 13020, module::cuLibraryGetModule as *mut c_void),
        b"cuLibraryUnload" => (12000, 13020, module::cuLibraryUnload as *mut c_void),
        b"cuModuleGetLoadingMode" => (11070, 13020, module::cuModuleGetLoadingMode as *mut c_void),
        b"cuGetExportTable" => (3000, 13020, tables::cuGetExportTable as *mut c_void),
        b"cuDevicePrimaryCtxRetain" => (7000, 13020, cuDevicePrimaryCtxRetain as *mut c_void),
        b"cuDevicePrimaryCtxRelease" if version <= 10999 => {
            (7000, 10999, cuDevicePrimaryCtxRelease as *mut c_void)
        }
        b"cuDevicePrimaryCtxRelease" => (11000, 13020, cuDevicePrimaryCtxRelease_v2 as *mut c_void),
        b"cuCtxSetCurrent" => (4000, 13020, cuCtxSetCurrent as *mut c_void),
        b"cuCtxGetCurrent" => (4000, 13020, cuCtxGetCurrent as *mut c_void),
        b"cuCtxGetDevice" if version <= 12999 => (2000, 12999, cuCtxGetDevice as *mut c_void),
        b"cuCtxPushCurrent" => (4000, 13020, cuCtxPushCurrent_v2 as *mut c_void),
        b"cuCtxPopCurrent" => (4000, 13020, cuCtxPopCurrent_v2 as *mut c_void),
        b"cuDeviceGetName" => (2000, 13020, device::cuDeviceGetName as *mut c_void),
        b"cuDeviceTotalMem" => (3020, 13020, device::cuDeviceTotalMem_v2 as *mut c_void),
        b"cuDeviceGetUuid" if version <= 11039 => {
            (9020, 11039, device::cuDeviceGetUuid as *mut c_void)
        }
        b"cuDeviceGetUuid" => (11040, 13020, device::cuDeviceGetUuid_v2 as *mut c_void),
        b"cuDeviceGetAttribute" => (2000, 13020, device::cuDeviceGetAttribute as *mut c_void),
        b"cuLaunchKernel" if flags & 2 != 0 => return Err(VERSION_UNAVAILABLE),
        b"cuLaunchKernel" => (4000, 13020, module::cuLaunchKernel as *mut c_void),
        b"cuModuleLoad" => (2000, 13020, module::cuModuleLoad as *mut c_void),
        b"cuModuleUnload" => (2000, 13020, module::cuModuleUnload as *mut c_void),
        b"cuModuleGetFunction" => (2000, 13020, module::cuModuleGetFunction as *mut c_void),
        b"cuFuncGetAttribute" => (2020, 13020, module::cuFuncGetAttribute as *mut c_void),
        b"cuInit" => (2000, 13020, cuInit as *mut c_void),
        b"cuDeviceGet" => (2000, 13020, cuDeviceGet as *mut c_void),
        b"cuDeviceGetCount" => (2000, 13020, cuDeviceGetCount as *mut c_void),
        b"cuDriverGetVersion" => (2020, 13020, cuDriverGetVersion as *mut c_void),
        b"cuGetErrorName" => (6000, 13020, cuGetErrorName as *mut c_void),
        b"cuGetErrorString" => (6000, 13020, cuGetErrorString as *mut c_void),
        b"cuCtxCreate" => (3020, 11039, cuCtxCreate_v2 as *mut c_void),
        b"cuCtxDestroy" => (4000, 13020, cuCtxDestroy_v2 as *mut c_void),
        b"cuCtxSynchronize" => (2000, 12999, cuCtxSynchronize as *mut c_void),
        b"cuMemAlloc" => (3020, 13020, cuMemAlloc_v2 as *mut c_void),
        b"cuMemFree" => (3020, 13020, cuMemFree_v2 as *mut c_void),
        b"cuMemHostAlloc" => (2020, 13020, cuMemHostAlloc as *mut c_void),
        b"cuMemHostGetDevicePointer" => (3020, 13020, cuMemHostGetDevicePointer_v2 as *mut c_void),
        b"cuMemFreeHost" => (2000, 13020, cuMemFreeHost as *mut c_void),
        // Per-thread default-stream variants have distinct entry points.
        b"cuMemcpyHtoD" | b"cuMemcpyDtoH" | b"cuMemcpyDtoD" | b"cuMemsetD8" if flags & 2 != 0 => {
            return Err(VERSION_UNAVAILABLE);
        }
        b"cuMemcpyHtoD" => (3020, 13020, cuMemcpyHtoD_v2 as *mut c_void),
        b"cuMemcpyDtoH" => (3020, 13020, cuMemcpyDtoH_v2 as *mut c_void),
        b"cuMemcpyDtoD" => (3020, 13020, cuMemcpyDtoD_v2 as *mut c_void),
        b"cuMemsetD8" => (3020, 13020, cuMemsetD8_v2 as *mut c_void),
        b"cuGetProcAddress" if version < 12000 => (11030, 11999, cuGetProcAddress as *mut c_void),
        b"cuGetProcAddress" => (12000, 13020, cuGetProcAddress_v2 as *mut c_void),
        _ => return Err(NOT_FOUND),
    };
    if (min..=max).contains(&version) {
        Ok(ptr)
    } else {
        Err(VERSION_UNAVAILABLE)
    }
}

unsafe fn lookup(
    name: *const c_char,
    out: *mut *mut c_void,
    version: i32,
    flags: u64,
    query: Option<*mut i32>,
) -> i32 {
    if name.is_null() || out.is_null() || version > 13020 || flags > 3 {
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
