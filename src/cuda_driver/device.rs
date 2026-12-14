//! Device identity and heap come from the context's RM connection. Fixed
//! limits are scoped to TU117 1f95 on 595.112.07 (see the device probe).
use super::*;
use std::ffi::c_char;

fn device(ordinal: i32) -> Result<&'static ContextDevice> {
    let dev = DEVICE.get().ok_or(NOT_INITIALIZED)?;
    if ordinal != 0 {
        return Err(BAD_DEVICE);
    }
    Ok(dev)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGetName(out: *mut c_char, length: i32, ordinal: i32) -> i32 {
    status((|| {
        let d = device(ordinal)?;
        if out.is_null() || length <= 0 {
            return Err(INVALID);
        }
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceTotalMem_v2(out: *mut usize, ordinal: i32) -> i32 {
    status((|| {
        let d = device(ordinal)?;
        if out.is_null() {
            return Err(INVALID);
        }
        let bytes = d.heap_bytes().map_err(error)?;
        // SAFETY: checked caller size_t slot.
        unsafe { out.write(bytes as usize) };
        Ok(())
    })())
}

// Keep distinct procedure identities for pre-11.4 and v2 UUID lookups,
// even though the physical UUID is also the v2 UUID on this non-MIG GPU.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGetUuid(out: *mut [u8; 16], ordinal: i32) -> i32 {
    status((|| {
        let d = device(ordinal)?;
        if out.is_null() {
            return Err(INVALID);
        }
        // SAFETY: CUuuid holds 16 bytes.
        unsafe { out.write(*d.uuid()) };
        Ok(())
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGetUuid_v2(out: *mut [u8; 16], ordinal: i32) -> i32 {
    // SAFETY: same ABI for this physical device without MIG.
    unsafe { cuDeviceGetUuid(out, ordinal) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGetAttribute(out: *mut i32, attribute: i32, ordinal: i32) -> i32 {
    status((|| {
        let d = device(ordinal)?;
        if out.is_null() {
            return Err(INVALID);
        }
        let value = match attribute {
            33 => d.info().pci_bus as i32,
            34 => d.info().pci_device as i32,
            50 => d.info().pci_domain as i32,
            other => tu117_limit(other).ok_or(INVALID)?,
        };
        // SAFETY: checked caller int slot.
        unsafe { out.write(value) };
        Ok(())
    })())
}

// CUDA hardware limits describe the board. API implementation coverage
// is tracked separately in the export ledger.
fn tu117_limit(attribute: i32) -> Option<i32> {
    Some(match attribute {
        1 => 1024,        // MAX_THREADS_PER_BLOCK
        2 => 1024,        // MAX_BLOCK_DIM_X
        3 => 1024,        // MAX_BLOCK_DIM_Y
        4 => 64,          // MAX_BLOCK_DIM_Z
        5 => 2147483647,  // MAX_GRID_DIM_X
        6 => 65535,       // MAX_GRID_DIM_Y
        7 => 65535,       // MAX_GRID_DIM_Z
        8 => 49152,       // MAX_SHARED_MEMORY_PER_BLOCK
        9 => 65536,       // TOTAL_CONSTANT_MEMORY
        10 => 32,         // WARP_SIZE
        11 => 2147483647, // MAX_PITCH
        12 => 65536,      // MAX_REGISTERS_PER_BLOCK
        13 => 1485000,    // CLOCK_RATE
        14 => 512,        // TEXTURE_ALIGNMENT
        15 => 1,          // GPU_OVERLAP
        16 => 16,         // MULTIPROCESSOR_COUNT
        17 => 0,          // KERNEL_EXEC_TIMEOUT
        18 => 0,          // INTEGRATED
        19 => 1,          // CAN_MAP_HOST_MEMORY
        20 => 0,          // COMPUTE_MODE
        21 => 131072,     // MAXIMUM_TEXTURE1D_WIDTH
        22 => 131072,     // MAXIMUM_TEXTURE2D_WIDTH
        23 => 65536,      // MAXIMUM_TEXTURE2D_HEIGHT
        24 => 16384,      // MAXIMUM_TEXTURE3D_WIDTH
        25 => 16384,      // MAXIMUM_TEXTURE3D_HEIGHT
        26 => 16384,      // MAXIMUM_TEXTURE3D_DEPTH
        27 => 32768,      // MAXIMUM_TEXTURE2D_LAYERED_WIDTH
        28 => 32768,      // MAXIMUM_TEXTURE2D_LAYERED_HEIGHT
        29 => 2048,       // MAXIMUM_TEXTURE2D_LAYERED_LAYERS
        30 => 512,        // SURFACE_ALIGNMENT
        31 => 1,          // CONCURRENT_KERNELS
        32 => 0,          // ECC_ENABLED
        35 => 0,          // TCC_DRIVER
        36 => 6001000,    // MEMORY_CLOCK_RATE
        37 => 128,        // GLOBAL_MEMORY_BUS_WIDTH
        38 => 1048576,    // L2_CACHE_SIZE
        39 => 1024,       // MAX_THREADS_PER_MULTIPROCESSOR
        40 => 3,          // ASYNC_ENGINE_COUNT
        41 => 1,          // UNIFIED_ADDRESSING
        42 => 32768,      // MAXIMUM_TEXTURE1D_LAYERED_WIDTH
        43 => 2048,       // MAXIMUM_TEXTURE1D_LAYERED_LAYERS
        44 => 1,          // CAN_TEX2D_GATHER
        45 => 32768,      // MAXIMUM_TEXTURE2D_GATHER_WIDTH
        46 => 32768,      // MAXIMUM_TEXTURE2D_GATHER_HEIGHT
        47 => 8192,       // MAXIMUM_TEXTURE3D_WIDTH_ALTERNATE
        48 => 8192,       // MAXIMUM_TEXTURE3D_HEIGHT_ALTERNATE
        49 => 32768,      // MAXIMUM_TEXTURE3D_DEPTH_ALTERNATE
        51 => 32,         // TEXTURE_PITCH_ALIGNMENT
        52 => 32768,      // MAXIMUM_TEXTURECUBEMAP_WIDTH
        53 => 32768,      // MAXIMUM_TEXTURECUBEMAP_LAYERED_WIDTH
        54 => 2046,       // MAXIMUM_TEXTURECUBEMAP_LAYERED_LAYERS
        55 => 32768,      // MAXIMUM_SURFACE1D_WIDTH
        56 => 131072,     // MAXIMUM_SURFACE2D_WIDTH
        57 => 65536,      // MAXIMUM_SURFACE2D_HEIGHT
        58 => 16384,      // MAXIMUM_SURFACE3D_WIDTH
        59 => 16384,      // MAXIMUM_SURFACE3D_HEIGHT
        60 => 16384,      // MAXIMUM_SURFACE3D_DEPTH
        61 => 32768,      // MAXIMUM_SURFACE1D_LAYERED_WIDTH
        62 => 2048,       // MAXIMUM_SURFACE1D_LAYERED_LAYERS
        63 => 32768,      // MAXIMUM_SURFACE2D_LAYERED_WIDTH
        64 => 32768,      // MAXIMUM_SURFACE2D_LAYERED_HEIGHT
        65 => 2048,       // MAXIMUM_SURFACE2D_LAYERED_LAYERS
        66 => 32768,      // MAXIMUM_SURFACECUBEMAP_WIDTH
        67 => 32768,      // MAXIMUM_SURFACECUBEMAP_LAYERED_WIDTH
        68 => 2046,       // MAXIMUM_SURFACECUBEMAP_LAYERED_LAYERS
        69 => 268435456,  // MAXIMUM_TEXTURE1D_LINEAR_WIDTH
        70 => 131072,     // MAXIMUM_TEXTURE2D_LINEAR_WIDTH
        71 => 65000,      // MAXIMUM_TEXTURE2D_LINEAR_HEIGHT
        72 => 2097120,    // MAXIMUM_TEXTURE2D_LINEAR_PITCH
        73 => 32768,      // MAXIMUM_TEXTURE2D_MIPMAPPED_WIDTH
        74 => 32768,      // MAXIMUM_TEXTURE2D_MIPMAPPED_HEIGHT
        75 => 7,          // COMPUTE_CAPABILITY_MAJOR
        76 => 5,          // COMPUTE_CAPABILITY_MINOR
        77 => 32768,      // MAXIMUM_TEXTURE1D_MIPMAPPED_WIDTH
        78 => 1,          // STREAM_PRIORITIES_SUPPORTED
        79 => 1,          // GLOBAL_L1_CACHE_SUPPORTED
        80 => 1,          // LOCAL_L1_CACHE_SUPPORTED
        81 => 65536,      // MAX_SHARED_MEMORY_PER_MULTIPROCESSOR
        82 => 65536,      // MAX_REGISTERS_PER_MULTIPROCESSOR
        83 => 1,          // MANAGED_MEMORY
        84 => 0,          // MULTI_GPU_BOARD
        85 => 0,          // MULTI_GPU_BOARD_GROUP_ID
        86 => 0,          // HOST_NATIVE_ATOMIC_SUPPORTED
        87 => 32,         // SINGLE_TO_DOUBLE_PRECISION_PERF_RATIO
        88 => 1,          // PAGEABLE_MEMORY_ACCESS
        89 => 1,          // CONCURRENT_MANAGED_ACCESS
        90 => 1,          // COMPUTE_PREEMPTION_SUPPORTED
        91 => 1,          // CAN_USE_HOST_POINTER_FOR_REGISTERED_MEM
        92 => 0,          // CAN_USE_STREAM_MEM_OPS_V1
        93 => 0,          // CAN_USE_64_BIT_STREAM_MEM_OPS_V1
        94 => 0,          // CAN_USE_STREAM_WAIT_VALUE_NOR_V1
        95 => 1,          // COOPERATIVE_LAUNCH
        96 => 1,          // COOPERATIVE_MULTI_DEVICE_LAUNCH
        97 => 65536,      // MAX_SHARED_MEMORY_PER_BLOCK_OPTIN
        98 => 0,          // CAN_FLUSH_REMOTE_WRITES
        99 => 1,          // HOST_REGISTER_SUPPORTED
        100 => 0,         // PAGEABLE_MEMORY_ACCESS_USES_HOST_PAGE_TABLES
        101 => 0,         // DIRECT_MANAGED_MEM_ACCESS_FROM_HOST
        102 => 1,         // VIRTUAL_ADDRESS_MANAGEMENT_SUPPORTED
        103 => 1,         // HANDLE_TYPE_POSIX_FILE_DESCRIPTOR_SUPPORTED
        104 => 0,         // HANDLE_TYPE_WIN32_HANDLE_SUPPORTED
        105 => 0,         // HANDLE_TYPE_WIN32_KMT_HANDLE_SUPPORTED
        106 => 16,        // MAX_BLOCKS_PER_MULTIPROCESSOR
        107 => 0,         // GENERIC_COMPRESSION_SUPPORTED
        108 => 0,         // MAX_PERSISTING_L2_CACHE_SIZE
        109 => 0,         // MAX_ACCESS_POLICY_WINDOW_SIZE
        110 => 0,         // GPU_DIRECT_RDMA_WITH_CUDA_VMM_SUPPORTED
        111 => 0,         // RESERVED_SHARED_MEMORY_PER_BLOCK
        112 => 1,         // SPARSE_CUDA_ARRAY_SUPPORTED
        113 => 0,         // READ_ONLY_HOST_REGISTER_SUPPORTED
        114 => 1,         // TIMELINE_SEMAPHORE_INTEROP_SUPPORTED
        115 => 1,         // MEMORY_POOLS_SUPPORTED
        116 => 0,         // GPU_DIRECT_RDMA_SUPPORTED
        117 => 1,         // GPU_DIRECT_RDMA_FLUSH_WRITES_OPTIONS
        118 => 0,         // GPU_DIRECT_RDMA_WRITES_ORDERING
        119 => 9,         // MEMPOOL_SUPPORTED_HANDLE_TYPES
        120 => 0,         // CLUSTER_LAUNCH
        121 => 1,         // DEFERRED_MAPPING_CUDA_ARRAY_SUPPORTED
        122 => 1,         // CAN_USE_64_BIT_STREAM_MEM_OPS
        123 => 1,         // CAN_USE_STREAM_WAIT_VALUE_NOR
        124 => 0,         // DMA_BUF_SUPPORTED
        125 => 1,         // IPC_EVENT_SUPPORTED
        126 => 1,         // MEM_SYNC_DOMAIN_COUNT
        127 => 0,         // TENSOR_MAP_ACCESS_SUPPORTED
        128 => 1,         // measured on 595.112.07
        129 => 0,         // UNIFIED_FUNCTION_POINTERS
        _ => return None,
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGetPCIBusId(out: *mut c_char, length: i32, ordinal: i32) -> i32 {
    status((|| {
        let d = device(ordinal)?.info();
        if length <= 0 || out.is_null() {
            return Err(INVALID);
        }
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
        if copied < bus.len() {
            return Err(INVALID);
        }
        Ok(())
    })())
}
