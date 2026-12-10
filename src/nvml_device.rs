//! Read-only NVML lifecycle and device identity on the Linux NVIDIA kernel UAPI.
//!
//! This is an independent backend, not a wrapper around NVIDIA's userspace
//! library. The supported ordinary paths are compared with that library on the
//! recorded GPU. Hotplug, MIG, excluded GPUs and vendor instrumentation remain
//! outside the current implementation. See evidence/device-api and device-backend.
#![allow(non_snake_case)]

use crate::linux_backend::{DeviceInfo, DriverSession};
use std::ffi::{CStr, c_char, c_void};
use std::sync::Mutex;

pub type NvmlDevice = *mut c_void;
const UNINITIALIZED: i32 = 1;
const INVALID_ARGUMENT: i32 = 2;
const NOT_FOUND: i32 = 6;
const INSUFFICIENT_SIZE: i32 = 7;
const UNKNOWN: i32 = 999;

struct State {
    references: u64,
    session: Option<DriverSession>,
}
static STATE: Mutex<State> = Mutex::new(State {
    references: 0,
    session: None,
});

pub(crate) fn with_initialized(operation: impl FnOnce(&DriverSession) -> i32) -> i32 {
    let Ok(state) = STATE.lock() else {
        return UNKNOWN;
    };
    match state.session.as_ref() {
        Some(session) => operation(session),
        None => UNINITIALIZED,
    }
}

fn token(device: &DeviceInfo) -> NvmlDevice {
    // Device handles are opaque C tokens. They are never dereferenced. Encoding
    // the kernel minor keeps aliases stable without allocating pointer objects.
    (0x4e56_0000usize + device.minor as usize + 1) as NvmlDevice
}

pub(crate) fn resolve(
    session: &DriverSession,
    handle: NvmlDevice,
) -> Result<(usize, &DeviceInfo), i32> {
    session
        .devices
        .iter()
        .enumerate()
        .find(|(_, device)| token(device) == handle)
        .ok_or(INVALID_ARGUMENT)
}

/// Initialize the read-only kernel-backed session; repeated calls are counted.
#[unsafe(no_mangle)]
pub extern "C" fn nvmlInit_v2() -> i32 {
    nvmlInitWithFlags(0)
}

/// Legacy initialization, supported for the validated single physical GPU path.
#[unsafe(no_mangle)]
pub extern "C" fn nvmlInit() -> i32 {
    nvmlInitWithFlags(0)
}

/// Initialize with the flags accepted by the observed vendor entry point.
#[unsafe(no_mangle)]
pub extern "C" fn nvmlInitWithFlags(flags: u32) -> i32 {
    let Ok(mut state) = STATE.lock() else {
        return UNKNOWN;
    };
    if state.session.is_some() {
        let Some(count) = state.references.checked_add(1) else {
            return UNKNOWN;
        };
        state.references = count;
        return 0;
    }
    match crate::linux_backend::connect(flags) {
        Ok(session) => {
            state.session = Some(session);
            state.references = 1;
            0
        }
        Err(status) => status,
    }
}

/// Release one reference. The last reference closes the held control device.
#[unsafe(no_mangle)]
pub extern "C" fn nvmlShutdown() -> i32 {
    let Ok(mut state) = STATE.lock() else {
        return UNKNOWN;
    };
    if state.references == 0 {
        return UNINITIALIZED;
    }
    state.references -= 1;
    if state.references == 0 {
        state.session = None;
    }
    0
}

/// Enumerate the physical GPUs returned by the kernel card-info ioctl.
///
/// # Safety
/// `count` must be null or writable for four bytes. Initialization is checked
/// before the output pointer, matching the recovered guard ordering.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetCount_v2(count: *mut u32) -> i32 {
    with_initialized(|session| {
        if count.is_null() {
            return INVALID_ARGUMENT;
        }
        // SAFETY: the caller grants the writable C output extent.
        unsafe {
            count.write_unaligned(session.devices.len() as u32);
        }
        0
    })
}

/// Legacy count, limited to the same physical-GPU set as the v2 implementation.
///
/// # Safety
/// Same output contract as `nvmlDeviceGetCount_v2`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetCount(count: *mut u32) -> i32 {
    // SAFETY: forwarded caller contract.
    unsafe { nvmlDeviceGetCount_v2(count) }
}

/// Resolve a current physical-device index to an opaque handle.
///
/// # Safety
/// `output` must be null or writable for one pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetHandleByIndex_v2(index: u32, output: *mut NvmlDevice) -> i32 {
    with_initialized(|session| {
        if output.is_null() {
            return INVALID_ARGUMENT;
        }
        let Some(device) = session.devices.get(index as usize) else {
            return INVALID_ARGUMENT;
        };
        // SAFETY: the caller grants pointer-sized output storage.
        unsafe {
            output.write_unaligned(token(device));
        }
        0
    })
}

/// Legacy handle lookup for the validated physical GPU set.
///
/// # Safety
/// Same output contract as `nvmlDeviceGetHandleByIndex_v2`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetHandleByIndex(index: u32, output: *mut NvmlDevice) -> i32 {
    with_initialized(|session| {
        if output.is_null() {
            return INVALID_ARGUMENT;
        }
        if let Some(device) = session.devices.get(index as usize) {
            // SAFETY: caller grants pointer-sized writable output.
            unsafe {
                output.write_unaligned(token(device));
            }
            return 0;
        }
        // The legacy implementation iterates accessible devices, updating the
        // caller's output along the way. Even an out-of-range request leaves
        // the last accessible device handle in that output, then returns 2.
        if let Some(device) = session.devices.last() {
            // SAFETY: caller grants pointer-sized writable output.
            unsafe {
                output.write_unaligned(token(device));
            }
        }
        INVALID_ARGUMENT
    })
}

/// Resolve a GPU UUID from the kernel-backed inventory.
///
/// # Safety
/// `uuid` must be null or a readable NUL-terminated string; `output` must be
/// null or writable for one pointer. Input and output must not overlap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetHandleByUUID(
    uuid: *const c_char,
    output: *mut NvmlDevice,
) -> i32 {
    with_initialized(|session| {
        if uuid.is_null() || output.is_null() {
            return INVALID_ARGUMENT;
        }
        // SAFETY: caller provides the NUL-terminated input string.
        let input = unsafe { CStr::from_ptr(uuid) }.to_bytes();
        let bare = input.strip_prefix(b"GPU-").unwrap_or(input);
        let Some(device) = session.devices.iter().find(|d| {
            d.uuid
                .as_bytes()
                .strip_prefix(b"GPU-")
                .unwrap_or(d.uuid.as_bytes())
                == bare
        }) else {
            return NOT_FOUND;
        };
        // SAFETY: caller provides pointer-sized writable output.
        unsafe {
            output.write_unaligned(token(device));
        }
        0
    })
}

unsafe extern "C" {
    fn __isoc99_sscanf(input: *const c_char, format: *const c_char, ...) -> i32;
}

// Recovered parser at original ELF VA 0x3a210. Reusing the same libc scanner
// preserves its signed/overflowing hexadecimal and whitespace behavior. A final
// %c makes a successful numeric parse with trailing data fail the exact count.
unsafe fn parse_pci(input: *const c_char) -> Result<(u32, u16, u16), i32> {
    let (mut domain, mut bus, mut device, mut function) = (0u32, 0u32, 0u32, 0u32);
    let mut trailing: c_char = 0;
    // SAFETY: caller supplies a C string; each conversion has correctly typed,
    // writable storage and the fixed format has no unbounded string conversion.
    let full = unsafe {
        __isoc99_sscanf(
            input,
            c"%x:%x:%x.%x%c".as_ptr(),
            &mut domain,
            &mut bus,
            &mut device,
            &mut function,
            &mut trailing,
        )
    };
    if full != 4 {
        // SAFETY: same C string and correctly typed output storage.
        let no_function = unsafe {
            __isoc99_sscanf(
                input,
                c"%x:%x:%x%c".as_ptr(),
                &mut domain,
                &mut bus,
                &mut device,
                &mut trailing,
            )
        };
        if no_function == 3 {
            function = 0;
        } else {
            // SAFETY: same C string and correctly typed output storage.
            let no_domain = unsafe {
                __isoc99_sscanf(
                    input,
                    c"%x:%x.%x%c".as_ptr(),
                    &mut bus,
                    &mut device,
                    &mut function,
                    &mut trailing,
                )
            };
            if no_domain != 3 {
                return Err(INVALID_ARGUMENT);
            }
            domain = 0;
        }
    }
    if function != 0 {
        return Err(INVALID_ARGUMENT);
    }
    // Original lookup narrows bus and device to 16 bits before searching.
    Ok((domain, bus as u16, device as u16))
}

/// Resolve a PCI address using the observed three-format hexadecimal parser.
///
/// # Safety
/// `bus_id` must be null or a readable NUL-terminated string; `output` must be
/// null or writable for one pointer. Input and output must not overlap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetHandleByPciBusId_v2(
    bus_id: *const c_char,
    output: *mut NvmlDevice,
) -> i32 {
    with_initialized(|session| {
        if bus_id.is_null() || output.is_null() {
            return INVALID_ARGUMENT;
        }
        // SAFETY: public caller grants the NUL-terminated input string.
        let (domain, bus, slot) = match unsafe { parse_pci(bus_id) } {
            Ok(value) => value,
            Err(status) => return status,
        };
        let Some(device) = session.devices.iter().find(|d| {
            d.pci_domain == domain && d.pci_bus == u32::from(bus) && d.pci_device == u32::from(slot)
        }) else {
            return NOT_FOUND;
        };
        // SAFETY: caller grants pointer-sized writable storage.
        unsafe {
            output.write_unaligned(token(device));
        }
        0
    })
}

/// Legacy PCI lookup for the supported physical GPU set.
///
/// # Safety
/// Same contract as `nvmlDeviceGetHandleByPciBusId_v2`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetHandleByPciBusId(
    bus_id: *const c_char,
    output: *mut NvmlDevice,
) -> i32 {
    // SAFETY: forwarded caller contract.
    unsafe { nvmlDeviceGetHandleByPciBusId_v2(bus_id, output) }
}

/// Read the current physical-device index.
///
/// # Safety
/// `index` must be null or writable for four bytes. Handles are not dereferenced.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetIndex(handle: NvmlDevice, index: *mut u32) -> i32 {
    with_initialized(|session| {
        if index.is_null() {
            return INVALID_ARGUMENT;
        }
        let Ok((position, _)) = resolve(session, handle) else {
            return INVALID_ARGUMENT;
        };
        // SAFETY: caller provides four writable output bytes.
        unsafe {
            index.write_unaligned(position as u32);
        }
        0
    })
}

/// Read the kernel device minor associated with this physical GPU.
///
/// # Safety
/// `minor` must be null or writable for four bytes. Handles are not dereferenced.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetMinorNumber(handle: NvmlDevice, minor: *mut u32) -> i32 {
    with_initialized(|session| {
        if minor.is_null() {
            return INVALID_ARGUMENT;
        }
        let Ok((_, device)) = resolve(session, handle) else {
            return INVALID_ARGUMENT;
        };
        // SAFETY: caller provides four writable output bytes.
        unsafe {
            minor.write_unaligned(device.minor);
        }
        0
    })
}

unsafe fn write_string(value: &str, output: *mut c_char, length: u32) -> i32 {
    if output.is_null() {
        return INVALID_ARGUMENT;
    }
    if (length as usize) <= value.len() {
        return INSUFFICIENT_SIZE;
    }
    // SAFETY: the public caller grants a length-byte writable region. Only the
    // string and its NUL are touched; the remaining bytes retain their contents.
    unsafe {
        std::ptr::copy_nonoverlapping(value.as_ptr(), output.cast(), value.len());
        output.cast::<u8>().add(value.len()).write(0);
    }
    0
}

unsafe fn device_string(
    handle: NvmlDevice,
    output: *mut c_char,
    length: u32,
    select: impl FnOnce(&DeviceInfo) -> &str,
) -> i32 {
    with_initialized(|session| {
        if output.is_null() {
            return INVALID_ARGUMENT;
        }
        let Ok((_, device)) = resolve(session, handle) else {
            return INVALID_ARGUMENT;
        };
        // SAFETY: forwarded public caller's writable-buffer contract.
        unsafe { write_string(select(device), output, length) }
    })
}

/// Query the driver-reported name of this physical GPU.
///
/// # Safety
/// `output` must be null or writable for `length` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetName(
    handle: NvmlDevice,
    output: *mut c_char,
    length: u32,
) -> i32 {
    // SAFETY: forwarded caller contract.
    unsafe { device_string(handle, output, length, |d| &d.name) }
}

/// Query the kernel-reported UUID of this physical GPU.
///
/// # Safety
/// `output` must be null or writable for `length` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetUUID(
    handle: NvmlDevice,
    output: *mut c_char,
    length: u32,
) -> i32 {
    // SAFETY: forwarded caller contract.
    unsafe { device_string(handle, output, length, |d| &d.uuid) }
}

/// Query the kernel-reported VBIOS version in the observed uppercase form.
///
/// # Safety
/// `output` must be null or writable for `length` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetVbiosVersion(
    handle: NvmlDevice,
    output: *mut c_char,
    length: u32,
) -> i32 {
    // SAFETY: forwarded caller contract.
    unsafe { device_string(handle, output, length, |d| &d.vbios) }
}

/// Query the kernel driver version checked during initialization.
///
/// # Safety
/// `output` must be null or writable for `length` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlSystemGetDriverVersion(output: *mut c_char, length: u32) -> i32 {
    with_initialized(|session| {
        // SAFETY: the caller grants the output buffer for the supplied length.
        unsafe { write_string(session.driver_version, output, length) }
    })
}

/// NVML's current PCI information layout. Old query variants write shorter
/// prefixes of this layout and deliberately leave later bytes untouched.
#[repr(C)]
pub struct NvmlPciInfo {
    pub bus_id_legacy: [c_char; 16],
    pub domain: u32,
    pub bus: u32,
    pub device: u32,
    pub pci_device_id: u32,
    pub pci_subsystem_id: u32,
    pub bus_id: [c_char; 32],
}

unsafe fn pci_info(handle: NvmlDevice, output: *mut NvmlPciInfo, version: u8) -> i32 {
    with_initialized(|session| {
        if output.is_null() {
            return INVALID_ARGUMENT;
        }
        let Ok((_, device)) = resolve(session, handle) else {
            return INVALID_ARGUMENT;
        };
        let mut legacy = format!(
            "{:04X}:{:02X}:{:02X}.{:X}",
            device.pci_domain, device.pci_bus, device.pci_device, device.pci_function
        );
        legacy.truncate(15);
        // SAFETY: the corresponding public ABI grants 32, 36, or 68 output
        // bytes. Individual writes preserve all unmodified array tails.
        unsafe {
            let bytes = output.cast::<u8>();
            let _ = write_string(&legacy, bytes.cast(), 16);
            for (offset, value) in [
                (16, device.pci_domain),
                (20, device.pci_bus),
                (24, device.pci_device),
                (28, device.device_id),
            ] {
                bytes.add(offset).cast::<u32>().write_unaligned(value);
            }
            if version >= 2 {
                bytes
                    .add(32)
                    .cast::<u32>()
                    .write_unaligned(device.subsystem_id);
            }
            if version >= 3 {
                let _ = write_string(&device.bus_id, bytes.add(36).cast(), 32);
            }
        }
        0
    })
}

/// Query the original 32-byte PCI layout.
///
/// # Safety
/// `output` must be null or writable for at least 32 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetPciInfo(handle: NvmlDevice, output: *mut NvmlPciInfo) -> i32 {
    // SAFETY: forwarded caller contract; this variant writes only the old prefix.
    unsafe { pci_info(handle, output, 1) }
}

/// Query the 36-byte PCI layout, including the subsystem ID.
///
/// # Safety
/// `output` must be null or writable for at least 36 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetPciInfo_v2(
    handle: NvmlDevice,
    output: *mut NvmlPciInfo,
) -> i32 {
    // SAFETY: forwarded caller contract.
    unsafe { pci_info(handle, output, 2) }
}

/// Query the current 68-byte PCI layout.
///
/// # Safety
/// `output` must be null or writable for at least 68 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetPciInfo_v3(
    handle: NvmlDevice,
    output: *mut NvmlPciInfo,
) -> i32 {
    // SAFETY: forwarded caller contract.
    unsafe { pci_info(handle, output, 3) }
}

/// Query the process command line using the recovered NVML file-read behavior.
///
/// # Safety
/// `output` must be null or writable for `length` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlSystemGetProcessName(
    pid: u32,
    output: *mut c_char,
    length: u32,
) -> i32 {
    with_initialized(|_| {
        // SAFETY: caller grants the buffer, and the session guard is held.
        unsafe { crate::process_name::get_process_name(pid, output, length) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uninitialized_guard_precedes_pointer_checks() {
        // Unit tests never initialize the hardware backend. Lifecycle is tested
        // in isolated live differential processes to avoid global test races.
        assert_eq!(nvmlShutdown(), UNINITIALIZED);
        assert_eq!(
            unsafe { nvmlDeviceGetCount_v2(std::ptr::null_mut()) },
            UNINITIALIZED
        );
        assert_eq!(
            unsafe { nvmlDeviceGetHandleByIndex_v2(0, std::ptr::null_mut()) },
            UNINITIALIZED
        );
    }
    #[test]
    fn pci_layout_matches_c_header() {
        assert_eq!(std::mem::size_of::<NvmlPciInfo>(), 68);
        assert_eq!(std::mem::offset_of!(NvmlPciInfo, domain), 16);
        assert_eq!(std::mem::offset_of!(NvmlPciInfo, bus_id), 36);
    }
    #[test]
    fn strings_preserve_tail_and_failure_buffers() {
        let mut bytes = [0xa5u8; 12];
        assert_eq!(
            unsafe { write_string("GPU", bytes.as_mut_ptr().cast(), 3) },
            INSUFFICIENT_SIZE
        );
        assert_eq!(bytes, [0xa5; 12]);
        assert_eq!(
            unsafe { write_string("GPU", bytes.as_mut_ptr().cast(), 4) },
            0
        );
        assert_eq!(&bytes[..4], b"GPU\0");
        assert_eq!(&bytes[4..], &[0xa5; 8]);
    }
}
