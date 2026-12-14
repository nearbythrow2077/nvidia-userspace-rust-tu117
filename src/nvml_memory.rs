//! Reconstructed physical-GPU NVML memory queries, pinned to release595.99.02.
//!
//! Real RM controls supply every sample. Legacy used includes reserved memory;
//! v2 preserves caller version/padding and rejects unknown versions with13.
//! See evidence/rm-memory for exact static paths and live ABI observations.
#![allow(non_snake_case)]

use crate::nvml_device::{NvmlDevice, success, with_device};

const NOT_SUPPORTED: i32 = 3;
const FUNCTION_NOT_FOUND: i32 = 13;
const MEMORY_V2_VERSION: u32 = 0x0200_0028;

#[repr(C)]
pub struct NvmlMemory {
    pub total: u64,
    pub free: u64,
    pub used: u64,
}

#[repr(C)]
pub struct NvmlMemoryV2 {
    pub version: u32,
    pub total: u64,
    pub reserved: u64,
    pub free: u64,
    pub used: u64,
}

/// Static mapping recovered from the original memory method's103-entry table.
/// BAR1 additionally maps rawRM0x40 to NOT_SUPPORTED before this shared map.
pub(crate) fn map_rm_status(status: u32) -> i32 {
    match status {
        0 => 0,
        31 | 59 | 84 => 2,
        86 => 3,
        27 => 4,
        3 | 102 => 10,
        15 => 15,
        98 => 16,
        89 => 17,
        23 | 99 => 19,
        81 => 20,
        26 => 23,
        85 => 27,
        _ => 999,
    }
}

unsafe fn write_legacy(values: [u64; 4], output: *mut NvmlMemory) -> i32 {
    let [total, reserved, free, used] = values;
    if total == 0 {
        return NOT_SUPPORTED;
    }
    // SAFETY: one 24-byte legacy record, possibly unaligned.
    unsafe {
        output.write_unaligned(NvmlMemory {
            total,
            free,
            used: reserved.wrapping_add(used),
        })
    };
    0
}

unsafe fn write_current(values: [u64; 4], output: *mut NvmlMemoryV2) -> i32 {
    // SAFETY: caller supplies40 writable bytes; version and padding are untouched.
    unsafe {
        let bytes = output.cast::<u8>();
        bytes.add(8).cast::<u64>().write_unaligned(values[0]);
        if values[0] == 0 {
            return NOT_SUPPORTED;
        }
        for (offset, value) in [(16, values[1]), (24, values[2]), (32, values[3])] {
            bytes.add(offset).cast::<u64>().write_unaligned(value);
        }
    }
    0
}

/// Query legacy total/free/used; used includes the reserved memory reported by v2.
///
/// # Safety
/// `output` must be null or writable for24 bytes. Handles belong to this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetMemoryInfo(
    handle: NvmlDevice,
    output: *mut NvmlMemory,
) -> i32 {
    with_device(handle, output, |session, _, device| {
        let values = session.client()?.memory_info(device)?;
        // SAFETY: forwarded caller's writable-buffer contract.
        success(unsafe { write_legacy(values, output) })
    })
}

/// Query the40-byte v2 layout with separate reserved and used memory counts.
///
/// # Safety
/// `output` must be null or readable/writable for40 bytes, with caller version
/// `0x02000028` in the first four bytes. Null/invalid handles return2 first.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetMemoryInfo_v2(
    handle: NvmlDevice,
    output: *mut NvmlMemoryV2,
) -> i32 {
    with_device(handle, output, |session, _, device| {
        // SAFETY: caller supplies at least the readable version word.
        if unsafe { output.cast::<u32>().read_unaligned() } != MEMORY_V2_VERSION {
            return Err(FUNCTION_NOT_FOUND);
        }
        let values = session.client()?.memory_info(device)?;
        // SAFETY: forwarded caller's writable-buffer contract.
        success(unsafe { write_current(values, output) })
    })
}

/// Query physical BAR1 total/free/used from the actual RM backend.
///
/// # Safety
/// `output` must be null or writable for24 bytes. Handles belong to this library.
/// Unknown handles are rejected safely; original null BAR1 can crash instead.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetBAR1MemoryInfo(
    handle: NvmlDevice,
    output: *mut NvmlMemory,
) -> i32 {
    with_device(handle, output, |session, _, device| {
        let values = session.client()?.bar1_info(device)?;
        // SAFETY: publish all three fields even on a zero total.
        unsafe { output.cast::<[u64; 3]>().write_unaligned(values) };
        if values[0] == 0 {
            Err(NOT_SUPPORTED)
        } else {
            Ok(())
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_layouts_and_offsets() {
        assert_eq!(std::mem::size_of::<NvmlMemory>(), 24);
        assert_eq!(std::mem::size_of::<NvmlMemoryV2>(), 40);
        assert_eq!(std::mem::offset_of!(NvmlMemoryV2, total), 8);
        assert_eq!(std::mem::offset_of!(NvmlMemoryV2, used), 32);
    }

    #[test]
    fn static_status_table_all_entries_and_out_of_range() {
        let table = include_str!("../evidence/rm-memory/memory-status-map.tsv");
        let mut count = 0;
        for line in table.lines() {
            let (input, expected) = line.split_once('\t').unwrap();
            assert_eq!(
                map_rm_status(input.parse().unwrap()),
                expected.parse::<i32>().unwrap()
            );
            count += 1;
        }
        assert_eq!(count, 103);
        assert_eq!(map_rm_status(103), 999);
        assert_eq!(map_rm_status(u32::MAX), 999);
    }

    #[test]
    fn legacy_includes_reserved_and_preserves_extent() {
        let mut bytes = [0xa5u8; 40];
        assert_eq!(
            unsafe { write_legacy([1000, 100, 700, 200], bytes.as_mut_ptr().cast()) },
            0
        );
        assert_eq!(u64::from_ne_bytes(bytes[16..24].try_into().unwrap()), 300);
        assert_eq!(&bytes[24..], &[0xa5; 16]);
        let before = bytes;
        assert_eq!(
            unsafe { write_legacy([0; 4], bytes.as_mut_ptr().cast()) },
            3
        );
        assert_eq!(bytes, before);
    }

    #[test]
    fn current_preserves_version_padding_tail_and_zero_partial_write() {
        let mut bytes = [0xa5u8; 56];
        let pointer = bytes.as_mut_ptr().cast();
        assert_eq!(unsafe { write_current([1000, 100, 700, 200], pointer) }, 0);
        assert_eq!(&bytes[..8], &[0xa5; 8]);
        assert_eq!(&bytes[40..], &[0xa5; 16]);
        let before = bytes;
        assert_eq!(unsafe { write_current([0; 4], pointer) }, 3);
        assert_eq!(&bytes[8..16], &[0; 8]);
        assert_eq!(&bytes[16..], &before[16..]);
    }
}
