//! Recovered ordinary physical-GPU clock discovery and frequency query.
//! Source identity and unimplemented alternate backends: evidence/clock/NOTES.md.
#![allow(non_snake_case)]
use crate::nvml_device::{NvmlDevice, resolve, with_initialized};

/// Fixed-size requests preserve the ioctl payload sizes (not slice sizes).
pub(crate) enum ClockRequest<'a> {
    Supported(&'a mut [u32; 2]),
    Domain(&'a mut [u32; 130]),
    Frequency(&'a mut [u32; 386]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ClockDomain {
    pub(crate) mask: u32,
    pub(crate) scale: u32,
}

/// Original initializes all four domains once, including independent failures.
/// Keep one cache per physical device for the lifetime of the driver session.
#[derive(Default, Debug)]
pub(crate) struct ClockCache {
    domains: Option<[Result<ClockDomain, i32>; 4]>,
}
impl ClockCache {
    pub(crate) fn domain(
        &mut self,
        clock_type: u32,
        control: &mut impl FnMut(ClockRequest<'_>) -> Result<(), i32>,
    ) -> Result<ClockDomain, i32> {
        if self.domains.is_none() {
            let mut supported = [0; 2];
            let support = control(ClockRequest::Supported(&mut supported));
            let mut domains = [Err(3); 4];
            for (kind, entry) in domains.iter_mut().enumerate() {
                *entry = support.and_then(|()| {
                    let api_domain = match kind {
                        0 => 1,
                        1 if supported[1] & 2 == 0 => 1,
                        1 => 2,
                        2 => 4,
                        _ => 8,
                    };
                    if supported[1] & api_domain == 0 {
                        return Err(3);
                    }
                    let mut request = [0; 130];
                    request[1] = 1;
                    request[2] = api_domain;
                    control(ClockRequest::Domain(&mut request))?;
                    Ok(ClockDomain {
                        mask: request[3],
                        scale: request[5],
                    })
                });
            }
            self.domains = Some(domains);
        }
        // Original support lookup initializes the cache even for an invalid type.
        self.domains
            .as_ref()
            .unwrap()
            .get(clock_type as usize)
            .copied()
            .unwrap_or(Err(3))
    }

    pub(crate) fn frequency(
        &mut self,
        clock_type: u32,
        mut control: impl FnMut(ClockRequest<'_>) -> Result<(), i32>,
    ) -> Result<u32, i32> {
        let domain = self.domain(clock_type, &mut control)?;
        let mut request = [0; 386];
        request[1] = 1;
        request[3] = domain.mask;
        control(ClockRequest::Frequency(&mut request))?;
        Ok(to_mhz(request[4], domain.scale))
    }
}

fn to_mhz(frequency: u32, scale: u32) -> u32 {
    // ELF0x108337: wide multiply, /100, truncate to u32, then /1000.
    // Truncation before the final division matters for synthetic overflow values.
    ((u64::from(frequency) * u64::from(scale) / 100) as u32) / 1000
}

/// Query the current clock frequency in MHz for graphics, SM, memory or video.
///
/// # Safety
/// `output` must be null or writable for four bytes. Unknown handles are rejected
/// without dereferencing them; only successful queries modify caller output.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvmlDeviceGetClockInfo(
    handle: NvmlDevice,
    clock_type: u32,
    output: *mut u32,
) -> i32 {
    with_initialized(|session| {
        let Ok((_, device)) = resolve(session, handle) else {
            return 2;
        };
        if output.is_null() {
            return 2;
        }
        match session.clock_info(device, clock_type) {
            Ok(value) => {
                // SAFETY: caller supplies four writable bytes; unaligned allowed.
                unsafe { output.write_unaligned(value) };
                0
            }
            Err(status) => status,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovery_caches_domain_errors_and_uses_discovered_values() {
        let mut cache = ClockCache::default();
        let mut supported_calls = 0;
        let mut domains = Vec::new();
        let mut control = |request: ClockRequest<'_>| match request {
            ClockRequest::Supported(p) => {
                assert_eq!(*p, [0, 0]);
                supported_calls += 1;
                p[1] = 15;
                Ok(())
            }
            ClockRequest::Domain(p) => {
                assert_eq!(p[1], 1);
                domains.push(p[2]);
                if p[2] == 2 {
                    return Err(4);
                }
                p[3] = p[2] << 9;
                p[5] = 125;
                Ok(())
            }
            ClockRequest::Frequency(p) => {
                assert_eq!(p[3], 4 << 9);
                p[4] = 405999;
                Ok(())
            }
        };
        assert_eq!(cache.frequency(2, &mut control), Ok(507));
        assert_eq!(cache.frequency(1, &mut control), Err(4));
        assert_eq!(cache.frequency(2, &mut control), Ok(507));
        assert_eq!(cache.frequency(4, &mut control), Err(3));
        assert_eq!(supported_calls, 1);
        assert_eq!(domains, [1, 2, 4, 8]);
    }
    #[test]
    fn sm_fallback_and_missing_domains() {
        let mut cache = ClockCache::default();
        let mut domains = Vec::new();
        let mut control = |request: ClockRequest<'_>| match request {
            ClockRequest::Supported(p) => {
                p[1] = 1;
                Ok(())
            }
            ClockRequest::Domain(p) => {
                domains.push(p[2]);
                p[3] = 256;
                p[5] = 100;
                Ok(())
            }
            ClockRequest::Frequency(_) => panic!("domain lookup must not read frequency"),
        };
        assert_eq!(
            cache.domain(1, &mut control),
            Ok(ClockDomain {
                mask: 256,
                scale: 100
            })
        );
        assert_eq!(cache.domain(2, &mut control), Err(3));
        assert_eq!(domains, [1, 1]);
    }
    #[test]
    fn percentage_scaling_preserves_original_truncation() {
        assert_eq!(to_mhz(405999, 100), 405);
        assert_eq!(to_mhz(405999, 125), 507);
        assert_eq!(to_mhz(0xffffffff, 101), 42949);
        assert_eq!(to_mhz(0xffffffff, 0xffffffff), 4_037_269);
        assert_eq!(to_mhz(999, 100), 0);
    }
}
