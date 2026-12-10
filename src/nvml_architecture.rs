//! Cached physical-device architecture and compute capability from RM595.99.02.
//! Mapping evidence is recorded under evidence/architecture/.
#![allow(non_snake_case)]
use crate::nvml_device::{NvmlDevice, resolve, with_initialized};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ArchitectureInfo {
    pub(crate) architecture: u32,
    pub(crate) compute: Option<(i32, i32)>,
}
impl ArchitectureInfo {
    pub(crate) fn from_response(params: [u32; 4]) -> Self {
        let architecture = match params[0] {
            0xe0 | 0xf0 | 0x100 => 2,
            0x110 | 0x120 => 3,
            0x130 => 4,
            0x140 | 0x150 => 5,
            0x160 => 6,
            0x170 => 7,
            0x180 => 9,
            0x190 => 8,
            0x1a0 | 0x1b0 => 10,
            _ => u32::MAX,
        };
        Self {
            architecture,
            compute: compute_capability(params[0], params[1]),
        }
    }
}

// Effective mapping recovered from tables0x1ddae0/0x1dd680 and decoder0x14a0d0.
fn compute_capability(architecture: u32, implementation: u32) -> Option<(i32, i32)> {
    match (architecture, implementation) {
        (0xe0, 0) | (0xe0, 4) | (0xe0, 6) | (0xe0, 7) | (0xe0, 13) => Some((3, 0)),
        (0xe0000040, 0) | (0xe0, 10) => Some((3, 2)),
        (0xf0, 0) | (0xf0, 1) | (0x100, 8) | (0x100, 6) => Some((3, 5)),
        (0xf0, 2) => Some((3, 7)),
        (0x110, 7) | (0x110, 8) => Some((5, 0)),
        (0x120, 0) | (0x120, 4) | (0x120, 6) => Some((5, 2)),
        (0x120, 11) | (0xe0000021, 0) | (0x120, 14) => Some((5, 3)),
        (0x130, 0) => Some((6, 0)),
        (0x130, 2) | (0x130, 4) | (0x130, 5) | (0x130, 6) | (0x130, 7) | (0x130, 8) => Some((6, 1)),
        (0x130, 11) => Some((6, 2)),
        (0x140, 0) | (0x140, 5) => Some((7, 0)),
        (0x150, 11) => Some((7, 2)),
        (0x160, 0) | (0x160, 2) | (0x160, 4) | (0x160, 6) | (0x160, 8) | (0x160, 7) => Some((7, 5)),
        (0x170, 0) | (0x170, 1) => Some((8, 0)),
        (0x170, 2) | (0x170, 3) | (0x170, 4) | (0x170, 6) | (0x170, 7) => Some((8, 6)),
        (0x180, 0) => Some((9, 0)),
        (0x190, 2) | (0x190, 3) | (0x190, 4) | (0x190, 6) | (0x190, 7) => Some((8, 9)),
        (0x1a0, 0) | (0x1a0, 2) => Some((10, 0)),
        (0x1a0, 3) | (0x1a0, 4) => Some((10, 3)),
        (0x1a0, 11) => Some((11, 0)),
        (0x1b0, 2) | (0x1b0, 3) | (0x1b0, 5) | (0x1b0, 6) | (0x1b0, 7) => Some((12, 0)),
        (0x1b0, 11) | (0x1b0, 12) => Some((12, 1)),
        _ => None,
    }
}

/// Return the recovered architecture enumeration.
///
/// # Safety
/// `output` must be null or writable for four bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetArchitecture(handle: NvmlDevice, output: *mut u32) -> i32 {
    with_initialized(|session| {
        let Ok((_, device)) = resolve(session, handle) else {
            return 2;
        };
        if output.is_null() {
            return 2;
        }
        match session.architecture_info(device) {
            Ok(info) => {
                // SAFETY: caller supplies the four-byte ABI extent.
                unsafe {
                    output.write_unaligned(info.architecture);
                }
                0
            }
            Err(status) => status,
        }
    })
}

/// Return CUDA compute capability major and minor for the physical device.
///
/// # Safety
/// Each output must be null or writable for four bytes. Aliasing is permitted;
/// the original writes major first, then minor. Errors preserve both outputs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetCudaComputeCapability(
    handle: NvmlDevice,
    major: *mut i32,
    minor: *mut i32,
) -> i32 {
    with_initialized(|session| {
        let Ok((_, device)) = resolve(session, handle) else {
            return 2;
        };
        if major.is_null() || minor.is_null() {
            return 2;
        }
        match session.architecture_info(device) {
            Ok(info) => match info.compute {
                Some((a, b)) => {
                    // SAFETY: caller supplies both four-byte ABI extents.
                    unsafe {
                        major.write_unaligned(a);
                        minor.write_unaligned(b);
                    }
                    0
                }
                None => 3,
            },
            Err(status) => status,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn architecture_and_compute_support_are_independent() {
        assert_eq!(
            ArchitectureInfo::from_response([0x160, 7, 0, 0]),
            ArchitectureInfo {
                architecture: 6,
                compute: Some((7, 5))
            }
        );
        assert_eq!(
            ArchitectureInfo::from_response([0x160, 99, 0, 0]),
            ArchitectureInfo {
                architecture: 6,
                compute: None
            }
        );
        assert_eq!(
            ArchitectureInfo::from_response([0xe0000040, 0, 0, 0]),
            ArchitectureInfo {
                architecture: u32::MAX,
                compute: Some((3, 2))
            }
        );
        assert_eq!(
            ArchitectureInfo::from_response([0xe0000023, 0, 0, 0]).architecture,
            u32::MAX
        );
    }
    #[test]
    fn compute_decode_special_cases() {
        assert_eq!(compute_capability(0xf0, 2), Some((3, 7)));
        assert_eq!(compute_capability(0x130, 0), Some((6, 0)));
        assert_eq!(compute_capability(0x130, 2), Some((6, 1)));
        assert_eq!(compute_capability(0x130, 11), Some((6, 2)));
        assert_eq!(compute_capability(0x170, 0), Some((8, 0)));
        assert_eq!(compute_capability(0x1b0, 12), Some((12, 1)));
    }
}
