//! Single-GPU CUDA VMM. One whole physical allocation per mapping.
//! Reserve address intervals separately from the ordinary allocation arena.
use super::*;
use std::collections::BTreeSet;

const PAGE: usize = 2 << 20;
const BASE: u64 = 1 << 36;
const LIMIT: u64 = 1 << 39;
const INVALID_HANDLE: i32 = 400;

struct Binding {
    id: u64,
    end: u64,
}

#[derive(Default)]
pub(super) struct Arena {
    reservations: BTreeMap<u64, u64>,
    live: BTreeSet<u64>,
    // Backing ownership moves to Session.device when access is granted.
    backing: BTreeMap<u64, Buffer>,
    mapped: BTreeMap<u64, Binding>,
}

impl Arena {
    pub(super) fn contains(&self, address: u64) -> bool {
        self.mapped.contains_key(&address)
    }

    fn reserve(&mut self, bytes: usize, align: usize) -> Result<u64> {
        if bytes == 0 || !bytes.is_multiple_of(4096) || (align != 0 && !align.is_power_of_two()) {
            return Err(INVALID);
        }
        let alignment = align.max(PAGE) as u64;
        let mut start = BASE.checked_next_multiple_of(alignment).ok_or(2)?;
        for (&base, &end) in &self.reservations {
            if start.saturating_add(bytes as u64) <= base {
                break;
            }
            start = end.checked_next_multiple_of(alignment).ok_or(2)?;
        }
        let end = start
            .checked_add(bytes as u64)
            .filter(|&x| x <= LIMIT)
            .ok_or(2)?;
        self.reservations.insert(start, end);
        Ok(start)
    }

    fn map(&mut self, addr: u64, bytes: usize, id: u64) -> Result<()> {
        if !self.live.contains(&id) {
            return Err(INVALID_HANDLE);
        }
        let end = addr.checked_add(bytes as u64).ok_or(INVALID)?;
        let (_, limit) = self
            .reservations
            .range(..=addr)
            .next_back()
            .ok_or(INVALID)?;
        if bytes == 0
            || end > *limit
            || !addr.is_multiple_of(PAGE as u64)
            || self
                .mapped
                .range(..end)
                .next_back()
                .is_some_and(|(_, b)| b.end > addr)
        {
            return Err(INVALID);
        }
        if self.mapped.values().any(|b| b.id == id) {
            return Err(UNSUPPORTED);
        }
        let buf = self.backing.get_mut(&id).ok_or(INVALID_HANDLE)?;
        if buf.len_bytes() != bytes {
            return Err(UNSUPPORTED);
        }
        buf.reserve_at(addr).map_err(error)?;
        self.mapped.insert(addr, Binding { id, end });
        Ok(())
    }

    // Support pool teardown covering multiple adjacent allocations.
    fn span(&self, start: u64, bytes: usize) -> Result<Vec<(u64, u64)>> {
        let stop = start.checked_add(bytes as u64).ok_or(INVALID)?;
        if bytes == 0 {
            return Err(INVALID);
        }
        let mut keys = Vec::new();
        let mut cursor = start;
        for (&addr, binding) in self.mapped.range(start..stop) {
            if cursor != addr {
                return Err(INVALID);
            }
            keys.push((addr, binding.id));
            cursor = binding.end;
        }
        if cursor != stop {
            return Err(INVALID);
        }
        Ok(keys)
    }
}

unsafe fn property(prop: *const [u32; 4]) -> Result<()> {
    if prop.is_null() {
        return Err(INVALID);
    }
    // SAFETY: first four words of CUmemAllocationProp describe allocation
    // type, handle types, location type and device ordinal.
    if unsafe { prop.read() } != [1, 0, 1, 0] {
        return Err(UNSUPPORTED);
    }
    Ok(())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemGetAllocationGranularity(
    out: *mut usize,
    prop: *const [u32; 4],
    option: u32,
) -> i32 {
    if DEVICE.get().is_none() {
        return NOT_INITIALIZED;
    }
    if out.is_null() || option > 1 {
        return INVALID;
    }
    // SAFETY: caller supplies a property record and a size_t output.
    if let Err(e) = unsafe { property(prop) } {
        return e;
    }
    unsafe { out.write(PAGE) };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemAddressReserve(
    out: *mut u64,
    bytes: usize,
    align: usize,
    hint: u64,
    flags: u64,
) -> i32 {
    current(|s| {
        if out.is_null() || flags != 0 {
            return Err(INVALID);
        }
        if hint != 0 {
            return Err(UNSUPPORTED);
        }
        let base = s.vmm.reserve(bytes, align)?;
        // SAFETY: writable CUdeviceptr output.
        unsafe { out.write(base) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuMemAddressFree(base: u64, bytes: usize) -> i32 {
    current(|s| {
        let end = base.checked_add(bytes as u64).ok_or(INVALID)?;
        if s.vmm.reservations.get(&base) != Some(&end)
            || s.vmm.mapped.range(base..end).next().is_some()
        {
            return Err(INVALID);
        }
        s.vmm.reservations.remove(&base);
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemCreate(
    out: *mut u64,
    bytes: usize,
    prop: *const [u32; 4],
    flags: u64,
) -> i32 {
    current(|s| {
        if out.is_null() || flags != 0 || bytes == 0 || !bytes.is_multiple_of(PAGE) {
            return Err(INVALID);
        }
        // SAFETY: caller owns property record and handle output slot.
        unsafe { property(prop) }?;
        let buffer = s.context.physical(bytes).map_err(error)?;
        let id = NEXT.fetch_add(1, Ordering::Relaxed) as u64;
        s.vmm.backing.insert(id, buffer);
        s.vmm.live.insert(id);
        unsafe { out.write(id) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuMemMap(addr: u64, bytes: usize, offset: usize, id: u64, flags: u64) -> i32 {
    if offset != 0 || flags != 0 {
        return UNSUPPORTED;
    }
    current(|s| s.vmm.map(addr, bytes, id))
}

#[unsafe(no_mangle)]
pub extern "C" fn cuMemRelease(id: u64) -> i32 {
    current(|s| {
        if !s.vmm.live.remove(&id) {
            return Err(INVALID_HANDLE);
        }
        if !s.vmm.mapped.values().any(|b| b.id == id) {
            s.vmm
                .backing
                .remove(&id)
                .ok_or(INVALID_HANDLE)?
                .free()
                .map_err(error)?;
        }
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemSetAccess(
    start: u64,
    bytes: usize,
    desc: *const [u32; 3],
    count: usize,
) -> i32 {
    if desc.is_null() || count != 1 {
        return INVALID;
    }
    // SAFETY: exactly one device-access descriptor, read/write on device zero.
    if unsafe { desc.read() } != [1, 0, 3] {
        return UNSUPPORTED;
    }
    current(|s| {
        for (addr, id) in s.vmm.span(start, bytes)? {
            if s.device.contains_key(&addr) {
                continue;
            }
            s.vmm
                .backing
                .get(&id)
                .ok_or(INVALID_HANDLE)?
                .enable_access()
                .map_err(error)?;
            let buf = s.vmm.backing.remove(&id).ok_or(INVALID_HANDLE)?;
            s.device.insert(addr, RefCell::new(buf));
        }
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuMemUnmap(start: u64, bytes: usize) -> i32 {
    current(|s| {
        for (addr, id) in s.vmm.span(start, bytes)? {
            if let Some(buf) = s.device.get_mut(&addr) {
                buf.get_mut().unmap_physical().map_err(error)?;
                let buf = s.device.remove(&addr).ok_or(INVALID)?.into_inner();
                s.vmm.backing.insert(id, buf);
            } else {
                s.vmm
                    .backing
                    .get_mut(&id)
                    .ok_or(INVALID_HANDLE)?
                    .unmap_physical()
                    .map_err(error)?;
            }
            s.vmm.mapped.remove(&addr);
            if !s.vmm.live.contains(&id) {
                s.vmm
                    .backing
                    .remove(&id)
                    .ok_or(INVALID_HANDLE)?
                    .free()
                    .map_err(error)?;
            }
        }
        Ok(())
    })
}
