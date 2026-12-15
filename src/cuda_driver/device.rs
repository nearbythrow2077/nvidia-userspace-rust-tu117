//! Device identity and heap come from the context's RM connection. Fixed
//! limits are scoped to TU117 1f95 on 595.112.07 (see the device probe).
use super::*;
use std::ffi::c_char;

fn device(ordinal: i32) -> Result<&'static ContextDevice> {
    let dev = DEVICE.get().ok_or(NOT_INITIALIZED)?;
    crate::reject_if(ordinal != 0, BAD_DEVICE)?;
    Ok(dev)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGetName(out: *mut c_char, length: i32, ordinal: i32) -> i32 {
    status((|| {
        let d = device(ordinal)?;
        crate::reject_if(out.is_null() || length <= 0, INVALID)?;
        let name = d.info().name.as_bytes();
        let length = length.min(64);
        let n = name.len().min(length as usize - 1);
        // SAFETY: caller provides length writable bytes, including the NUL.
        unsafe {
            out.cast::<u8>().copy_from_nonoverlapping(name.as_ptr(), n);
            out.add(n).write_bytes(0, length as usize - n);
        }
        Ok(())
    })())
}

// Resolve the ordinal before checking the output, as in the driver ABI.
unsafe fn device_output<T>(
    ordinal: i32,
    out: *mut T,
    query: impl FnOnce(&ContextDevice) -> Result<T>,
) -> i32 {
    status(device(ordinal).and_then(|dev| {
        crate::reject_if(out.is_null(), INVALID)?;
        let value = query(dev)?;
        // SAFETY: each caller forwards the matching C output slot.
        unsafe { out.write(value) };
        Ok(())
    }))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceTotalMem_v2(out: *mut usize, ordinal: i32) -> i32 {
    // SAFETY: size_t output.
    unsafe {
        device_output(ordinal, out, |d| {
            d.heap_bytes().map(|v| v as usize).map_err(error)
        })
    }
}

// Keep distinct procedure identities for pre-11.4 and v2 UUID lookups,
// even though the physical UUID is also the v2 UUID on this non-MIG GPU.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGetUuid(out: *mut [u8; 16], ordinal: i32) -> i32 {
    // SAFETY: CUuuid holds 16 bytes.
    unsafe { device_output(ordinal, out, |d| Ok(*d.uuid())) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGetUuid_v2(out: *mut [u8; 16], ordinal: i32) -> i32 {
    // SAFETY: same ABI for this physical device without MIG.
    unsafe { cuDeviceGetUuid(out, ordinal) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGetAttribute(out: *mut i32, attribute: i32, ordinal: i32) -> i32 {
    // SAFETY: writable int output.
    unsafe {
        device_output(ordinal, out, |d| {
            Ok(match attribute {
                33 => d.info().pci_bus as i32,
                34 => d.info().pci_device as i32,
                50 => d.info().pci_domain as i32,
                other => tu117_limit(other).ok_or(INVALID)?,
            })
        })
    }
}

// CUDA hardware limits describe the board. API implementation coverage
// is tracked separately in the export ledger.
fn tu117_limit(attribute: i32) -> Option<i32> {
    Some(match attribute {
        1..=3 => 1_024,      // MAX_THREADS_PER_BLOCK and MAX_BLOCK_DIM_X/Y
        4 => 64,             // MAX_BLOCK_DIM_Z
        5 => 2_147_483_647,  // MAX_GRID_DIM_X
        6..=7 => 65_535,     // MAX_GRID_DIM_Y/Z
        8 => 49_152,         // MAX_SHARED_MEMORY_PER_BLOCK
        9 => 65_536,         // TOTAL_CONSTANT_MEMORY
        10 => 32,            // WARP_SIZE
        11 => 2_147_483_647, // MAX_PITCH
        12 => 65_536,        // MAX_REGISTERS_PER_BLOCK
        13 => 1_485_000,     // CLOCK_RATE
        14 => 512,           // TEXTURE_ALIGNMENT
        15 => 1,             // GPU_OVERLAP
        16 => 16,            // MULTIPROCESSOR_COUNT
        17..=18 => 0,        // KERNEL_EXEC_TIMEOUT and INTEGRATED
        19 => 1,             // CAN_MAP_HOST_MEMORY
        20 => 0,             // COMPUTE_MODE
        21..=22 => 131_072,  // MAXIMUM_TEXTURE1D_WIDTH and MAXIMUM_TEXTURE2D_WIDTH
        23 => 65_536,        // MAXIMUM_TEXTURE2D_HEIGHT
        24..=26 => 16_384,   // MAXIMUM_TEXTURE3D dimensions
        27..=28 => 32_768,   // MAXIMUM_TEXTURE2D_LAYERED dimensions
        29 => 2_048,         // MAXIMUM_TEXTURE2D_LAYERED_LAYERS
        30 => 512,           // SURFACE_ALIGNMENT
        31 => 1,             // CONCURRENT_KERNELS
        32 => 0,             // ECC_ENABLED
        35 => 0,             // TCC_DRIVER
        36 => 6_001_000,     // MEMORY_CLOCK_RATE
        37 => 128,           // GLOBAL_MEMORY_BUS_WIDTH
        38 => 1_048_576,     // L2_CACHE_SIZE
        39 => 1_024,         // MAX_THREADS_PER_MULTIPROCESSOR
        40 => 3,             // ASYNC_ENGINE_COUNT
        41 => 1,             // UNIFIED_ADDRESSING
        42 => 32_768,        // MAXIMUM_TEXTURE1D_LAYERED_WIDTH
        43 => 2_048,         // MAXIMUM_TEXTURE1D_LAYERED_LAYERS
        44 => 1,             // CAN_TEX2D_GATHER
        45..=46 => 32_768,   // MAXIMUM_TEXTURE2D_GATHER dimensions
        47..=48 => 8_192,    // MAXIMUM_TEXTURE3D alternate width and height
        49 => 32_768,        // MAXIMUM_TEXTURE3D_DEPTH_ALTERNATE
        51 => 32,            // TEXTURE_PITCH_ALIGNMENT
        52..=53 => 32_768,   // MAXIMUM_TEXTURECUBEMAP dimensions
        54 => 2_046,         // MAXIMUM_TEXTURECUBEMAP_LAYERED_LAYERS
        55 => 32_768,        // MAXIMUM_SURFACE1D_WIDTH
        56 => 131_072,       // MAXIMUM_SURFACE2D_WIDTH
        57 => 65_536,        // MAXIMUM_SURFACE2D_HEIGHT
        58..=60 => 16_384,   // MAXIMUM_SURFACE3D dimensions
        61 => 32_768,        // MAXIMUM_SURFACE1D_LAYERED_WIDTH
        62 => 2_048,         // MAXIMUM_SURFACE1D_LAYERED_LAYERS
        63..=64 => 32_768,   // MAXIMUM_SURFACE2D_LAYERED dimensions
        65 => 2_048,         // MAXIMUM_SURFACE2D_LAYERED_LAYERS
        66..=67 => 32_768,   // MAXIMUM_SURFACECUBEMAP dimensions
        68 => 2_046,         // MAXIMUM_SURFACECUBEMAP_LAYERED_LAYERS
        69 => 268_435_456,   // MAXIMUM_TEXTURE1D_LINEAR_WIDTH
        70 => 131_072,       // MAXIMUM_TEXTURE2D_LINEAR_WIDTH
        71 => 65_000,        // MAXIMUM_TEXTURE2D_LINEAR_HEIGHT
        72 => 2_097_120,     // MAXIMUM_TEXTURE2D_LINEAR_PITCH
        73..=74 => 32_768,   // MAXIMUM_TEXTURE2D_MIPMAPPED dimensions
        75 => 7,             // COMPUTE_CAPABILITY_MAJOR
        76 => 5,             // COMPUTE_CAPABILITY_MINOR
        77 => 32_768,        // MAXIMUM_TEXTURE1D_MIPMAPPED_WIDTH
        81..=82 => 65_536,   // Shared bytes and registers per multiprocessor
        87 => 32,            // SINGLE_TO_DOUBLE_PRECISION_PERF_RATIO
        97 => 65_536,        // MAX_SHARED_MEMORY_PER_BLOCK_OPTIN
        106 => 16,           // MAX_BLOCKS_PER_MULTIPROCESSOR
        119 => 9,            // MEMPOOL_SUPPORTED_HANDLE_TYPES
        // All remaining attributes in this measured range are zero or one.
        78..=80 | 83 | 88..=91 | 95 | 96 | 99 | 102 | 103 => 1,
        112 | 114 | 115 | 117 | 121..=123 | 125 | 126 | 128 => 1,
        78..=129 => 0,

        _ => return None,
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGetPCIBusId(out: *mut c_char, length: i32, ordinal: i32) -> i32 {
    status((|| {
        let d = device(ordinal)?.info();
        crate::reject_if(length <= 0 || out.is_null(), INVALID)?;
        let bus = format!(
            "{:04x}:{:02x}:{:02x}.{}",
            d.pci_domain, d.pci_bus, d.pci_device, d.pci_function
        );
        let copied = bus.len().min(length as usize - 1);
        // SAFETY: the caller supplies at least length writable bytes.
        unsafe {
            out.cast::<u8>()
                .copy_from_nonoverlapping(bus.as_ptr(), copied);
            out.add(copied).write(0);
        }
        crate::reject_if(copied < bus.len(), INVALID)?;
        Ok(())
    })())
}
