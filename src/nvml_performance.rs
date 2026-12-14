//! Ordinary physical-GPU performance state path, pinned to 595.99.02.
//! The legacy power-state query uses the same original validator and RM method.
//! Alternate capability paths and the original platform-specific P0 adjustment
//! remain outside this scope; see evidence/performance/NOTES.md.
#![allow(non_snake_case)]
use crate::nvml_device::scalar_query;

/// Original table at ELF VA 0x2245a0 matches exact masks, not a bit scan of
/// arbitrary values. Zero, multi-bit masks and bits above P15 return UNKNOWN.
pub(crate) fn decode_pstate(mask: u32) -> u32 {
    if mask.is_power_of_two() && mask <= (1 << 15) {
        mask.trailing_zeros()
    } else {
        32
    }
}

scalar_query!(nvmlDeviceGetPerformanceState => |s, _i, d| s.client()?.performance_state(d)?);
scalar_query!(nvmlDeviceGetPowerState => |s, _i, d| s.client()?.performance_state(d)?);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_masks_and_unknown_values() {
        for bit in 0..32 {
            assert_eq!(decode_pstate(1 << bit), if bit < 16 { bit } else { 32 });
        }
        assert_eq!(decode_pstate(0), 32);
        assert_eq!(decode_pstate(u32::MAX), 32);
        for low in 0..16 {
            for high in low + 1..16 {
                assert_eq!(decode_pstate((1 << low) | (1 << high)), 32);
            }
        }
    }
}
