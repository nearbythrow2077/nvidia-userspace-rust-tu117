//! Ordinary physical-device utilization path recovered from 595.99.02.
#![allow(non_snake_case)]
use crate::nvml_device::{NvmlDevice, with_device};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NvmlUtilization {
    pub gpu: u32,
    pub memory: u32,
}

pub(crate) enum UtilizationRequest<'a> {
    /// Shared cached clock-domain lookup. The returned scale is discarded.
    Domain(u32, &'a mut u32),
    /// RM command 0x2080a097, exactly 1168 bytes.
    Rates(&'a mut [u32; 292]),
}

/// Output is cleared before attachment/discovery in the original. Consequently
/// callers must publish the returned output even on an error status.
pub(crate) fn query(
    mut control: impl FnMut(UtilizationRequest<'_>) -> Result<(), i32>,
) -> (i32, NvmlUtilization) {
    let mut output = NvmlUtilization::default();
    let mut params = [0u32; 292];
    let mut count = 0usize;
    let mut last_status = 3;
    for _ in 0..2 {
        // The original indexes source type by successful-entry count, not by
        // loop iteration. A failed graphics lookup is therefore tried twice.
        match control(UtilizationRequest::Domain(
            [0, 2][count],
            &mut params[1 + 4 * count],
        )) {
            Ok(()) => {
                count += 1;
                last_status = 0;
            }
            Err(status) => last_status = status,
        }
    }
    if count == 0 {
        return (last_status, output);
    }
    params[0] = count as u32;
    if let Err(status) = control(UtilizationRequest::Rates(&mut params)) {
        return (status, output);
    }
    // Returned count and masks do not select the destination. Keep the local
    // request count and order; a malformed second percentage preserves gpu.
    for index in 0..count {
        let value = params[2 + 4 * index];
        if value > 100 {
            return (999, output);
        }
        if index == 0 {
            output.gpu = value;
        } else {
            output.memory = value;
        }
    }
    (0, output)
}

/// Read GPU and memory-controller utilization percentages.
///
/// # Safety
/// `output` must be null or writable for eight bytes. Unknown handles are
/// rejected without dereferencing them. Recovered backend errors clear output;
/// a malformed second response may leave a successfully written GPU value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetUtilizationRates(
    handle: NvmlDevice,
    output: *mut NvmlUtilization,
) -> i32 {
    with_device(handle, output, |s, _, d| {
        // Even a poisoned RM lock must publish zeroes.
        let (status, value) = match s.client() {
            Ok(mut rm) => rm.utilization(d),
            Err(status) => (status, NvmlUtilization::default()),
        };
        // SAFETY: caller provides the eight-byte writable ABI extent.
        unsafe { output.write_unaligned(value) };
        crate::nvml_device::success(status)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookup_failure_retries_first_source() {
        let mut types = Vec::new();
        let result = query(|request| match request {
            UtilizationRequest::Domain(kind, _) => {
                types.push(kind);
                Err(3)
            }
            UtilizationRequest::Rates(_) => panic!("no successful domain"),
        });
        assert_eq!(types, vec![0, 0]);
        assert_eq!(result, (3, NvmlUtilization::default()));
    }
    #[test]
    fn returned_count_ignored_and_partial_error_preserves_gpu() {
        let result = query(|request| {
            match request {
                UtilizationRequest::Domain(kind, mask) => *mask = if kind == 0 { 1 } else { 16 },
                UtilizationRequest::Rates(params) => {
                    assert_eq!(params[0], 2);
                    assert_eq!(params[1], 1);
                    assert_eq!(params[5], 16);
                    params[0] = 0;
                    params[2] = 42;
                    params[6] = 101;
                }
            }
            Ok(())
        });
        assert_eq!(result, (999, NvmlUtilization { gpu: 42, memory: 0 }));
    }
}
