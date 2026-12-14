//! Physical-GPU temperature path recovered from595.99.02.
//! Thermal discovery and retry policy are corroborated with synthetic replies
//! supplied only to owned original-NVML processes; see evidence/temperature.
#![allow(non_snake_case)]
use crate::nvml_device::scalar_query;

/// The original stores seven entries in its fixed thermal target cache. Reject
/// an oversized report safely rather than reproducing its unchecked overwrite.
pub(crate) fn discover_gpu(
    mut query: impl FnMut(u32, u32) -> Result<u32, i32>,
) -> Result<u32, i32> {
    let count = query(0x100, 0)?;
    if count > 7 {
        return Err(999);
    }
    let mut gpu = None;
    for index in 0..count {
        let kind = query(0x101, index)?;
        match kind {
            1 => {
                if gpu.is_none() {
                    gpu = Some(index);
                }
            }
            2 | 8 | 16 | 32 | 64 | 128 => {}
            _ => return Err(2),
        }
    }
    gpu.ok_or(3)
}

pub(crate) fn read_temperature(
    index: u32,
    mut query: impl FnMut(u32, u32) -> Result<u32, i32>,
    mut delay: impl FnMut(),
) -> Result<u32, i32> {
    for _ in 0..5 {
        match query(0x1500, index) {
            Ok(value) if (value as i32) > 0 => {
                return if value <= 250 { Ok(value) } else { Err(999) };
            }
            Err(15) => return Err(15),
            _ => delay(),
        }
    }
    Err(999)
}

pub(crate) fn instruction_status(executed: u32, status: u32) -> Result<(), i32> {
    if executed == 0 {
        Err(999)
    } else {
        match status {
            0 => Ok(()),
            86 => Err(3),
            _ => Err(999),
        }
    }
}

scalar_query!(nvmlDeviceGetTemperature, sensor => |s, _i, d| {
    if sensor != 0 { return Err(2); }
    s.client()?.temperature(d)?
});

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovery_finds_first_gpu_after_other_targets_and_validates_all() {
        let mut ops = Vec::new();
        let result = discover_gpu(|op, index| {
            ops.push((op, index));
            Ok(if op == 0x100 {
                3
            } else {
                [2, 1, 1][index as usize]
            })
        });
        assert_eq!(result, Ok(1));
        assert_eq!(ops, [(0x100, 0), (0x101, 0), (0x101, 1), (0x101, 2)]);
        assert_eq!(
            discover_gpu(|op, i| Ok(if op == 0x100 { 2 } else { [1, 4][i as usize] })),
            Err(2)
        );
    }
    #[test]
    fn discovery_errors_and_unsupported_inventory() {
        assert_eq!(discover_gpu(|_, _| Ok(0)), Err(3));
        assert_eq!(
            discover_gpu(|op, _| Ok(if op == 0x100 { 1 } else { 2 })),
            Err(3)
        );
        assert_eq!(discover_gpu(|_, _| Err(15)), Err(15));
        assert_eq!(discover_gpu(|_, _| Ok(8)), Err(999));
        for kind in [0, 3, 4, 5, 127, 256, u32::MAX] {
            assert_eq!(
                discover_gpu(|op, _| Ok(if op == 0x100 { 1 } else { kind })),
                Err(2)
            );
        }
    }
    #[test]
    fn retry_and_caller_visible_error_policy() {
        for reply in [Ok(0), Ok(u32::MAX), Err(3), Err(999)] {
            let mut calls = 0;
            let mut delays = 0;
            assert_eq!(
                read_temperature(
                    2,
                    |op, i| {
                        assert_eq!((op, i), (0x1500, 2));
                        calls += 1;
                        reply
                    },
                    || delays += 1
                ),
                Err(999)
            );
            assert_eq!((calls, delays), (5, 5));
        }
        let mut delays = 0;
        assert_eq!(read_temperature(0, |_, _| Err(15), || delays += 1), Err(15));
        assert_eq!(
            read_temperature(0, |_, _| Ok(251), || delays += 1),
            Err(999)
        );
        assert_eq!(read_temperature(0, |_, _| Ok(250), || delays += 1), Ok(250));
        assert_eq!(delays, 0);
        let mut replies = [Ok(0), Err(3), Ok(50)].into_iter();
        assert_eq!(
            read_temperature(0, |_, _| replies.next().unwrap(), || delays += 1),
            Ok(50)
        );
        assert_eq!(delays, 2);
    }
    #[test]
    fn instruction_status_is_distinct_from_rm_status() {
        assert_eq!(instruction_status(0, 0), Err(999));
        assert_eq!(instruction_status(1, 0), Ok(()));
        assert_eq!(instruction_status(2, 0), Ok(()));
        assert_eq!(instruction_status(1, 86), Err(3));
        assert_eq!(instruction_status(1, 15), Err(999));
    }
}
