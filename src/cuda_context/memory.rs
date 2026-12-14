//! RM allocations in a context's private UVM VA space. No GPU submission.
//! See evidence/cuda/memory.md for the packet layouts and validation limits.
use super::{
    Context, ContextError, DeviceConnection, Mapping, Packet, Result, RmClient, backing_memory,
    cpu_map, uvm,
};
use std::collections::BTreeMap;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::rc::Rc;
use std::time::{Duration, Instant};

// Policy for this 4 GiB board. Leave the ring and GR registration window
// below the arena. GPU addresses are independent of Linux mmap addresses.
const BASE: u64 = 0x2_04a0_0000;
const END: u64 = BASE + (1 << 32);
const ALIGN: usize = 64 * 1024;

#[derive(Default)]
pub(super) struct Ranges(BTreeMap<u64, u64>);

impl Ranges {
    fn reserve(&mut self, bytes: usize) -> Result<(u64, usize)> {
        let size = bytes
            .checked_next_multiple_of(ALIGN)
            .filter(|&n| n != 0)
            .ok_or(ContextError::InvalidSize)?;
        let mut base = BASE;
        for (&start, &end) in &self.0 {
            if start - base >= size as u64 {
                break;
            }
            base = end;
        }
        if END - base < size as u64 {
            return Err(ContextError::OutOfAddressSpace);
        }
        self.0.insert(base, base + size as u64);
        Ok((base, size))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryKind {
    Device,
    PinnedHost,
}

impl MemoryKind {
    fn request(self, client: u32, size: usize) -> (u32, Packet<128>) {
        match self {
            Self::Device => (0x40, backing_memory(client, size as u64, ALIGN as u64)),
            Self::PinnedHost => {
                let mut params = Packet::zeroed();
                params.u32(0, client);
                // NVOS32_ALLOC_FLAGS_ALIGNMENT_FORCE | MAP_NOT_REQUIRED.
                params.u32(8, 0x100 | 0x8000);
                // NVOS32_ATTR_LOCATION_PCI, PHYSICALITY_NONCONTIGUOUS,
                // COHERENCY_CACHED. No persistent-vidmem flag for host pages.
                params.u32(24, (1 << 25) | (1 << 27) | (1 << 29));
                params.u64(64, size as u64);
                params.u64(72, 4096);
                (0x3e, params)
            }
        }
    }
}

pub(super) fn create_range(fd: &File, base: u64, size: usize) -> Result<()> {
    let mut range = Packet::<24>::zeroed();
    range.u64(0, base);
    range.u64(8, size as u64);
    uvm(fd, 0x49, &mut range, 16)
}

pub(super) fn map_range(
    fd: &File,
    rm: &RmClient,
    owner: &DeviceConnection,
    handle: u32,
    base: u64,
    size: usize,
) -> Result<()> {
    let (client, control) = rm.root();
    let mut map = Packet::<9264>::zeroed();
    map.u64(0, base);
    map.u64(8, size as u64);
    map.bytes(24, &owner.uuid);
    map.u32(40, 1); // UvmGpuMappingType read/write
    map.u64(9240, 1);
    map.u32(9248, control.as_raw_fd() as u32);
    map.u32(9252, client);
    map.u32(9256, handle);
    uvm(fd, 0x21, &mut map, 9260)
}

pub(super) enum ContextRef<'a> {
    Borrowed(&'a Context),
    Shared(Rc<Context>),
}

impl std::ops::Deref for ContextRef<'_> {
    type Target = Context;
    fn deref(&self) -> &Context {
        match self {
            Self::Borrowed(ctx) => ctx,
            Self::Shared(ctx) => ctx,
        }
    }
}

#[derive(PartialEq)]
enum Placement {
    CpuAndGpu,
    #[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
    GpuOnly,
    Physical,
}

/// An RM buffer with optional CPU and GPU mappings. A borrow
/// or a shared owner keeps the context alive until the allocation drops.
pub struct Allocation<'a> {
    pub(super) context: ContextRef<'a>,
    base: u64,
    bytes: usize,
    handle: Option<u32>,
    cpu: Option<Mapping>,
    has_range: bool,
    released: bool,
}

impl Context {
    fn uvm(&self) -> &File {
        self.uvm_fd
            .as_ref()
            .expect("initialized context owns a UVM fd")
    }

    /// Map one allocation into both address spaces. Device allocations
    /// consume BAR1 while mapped. Intended for small, idle-context probes.
    pub fn allocate(&self, kind: MemoryKind, bytes: usize) -> Result<Allocation<'_>> {
        Self::allocate_in(
            ContextRef::Borrowed(self),
            kind,
            bytes,
            Placement::CpuAndGpu,
        )
    }

    /// For handle registries which retain allocations across API calls.
    pub fn allocate_shared(
        self: &Rc<Self>,
        kind: MemoryKind,
        bytes: usize,
    ) -> Result<Allocation<'static>> {
        Self::allocate_in(
            ContextRef::Shared(Rc::clone(self)),
            kind,
            bytes,
            Placement::CpuAndGpu,
        )
    }

    /// CUDA device pointers are accessed by GPU engines. Skip the host
    /// aperture so ordinary device allocations are limited by VRAM, not BAR1.
    #[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
    pub(crate) fn device_buffer(self: &Rc<Self>, bytes: usize) -> Result<Allocation<'static>> {
        Self::allocate_in(
            ContextRef::Shared(Rc::clone(self)),
            MemoryKind::Device,
            bytes,
            Placement::GpuOnly,
        )
    }

    /// Allocate a device backing without assigning a GPU address yet.
    #[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
    pub(crate) fn physical(self: &Rc<Self>, bytes: usize) -> Result<Allocation<'static>> {
        Self::allocate_in(
            ContextRef::Shared(Rc::clone(self)),
            MemoryKind::Device,
            bytes,
            Placement::Physical,
        )
    }

    fn allocate_in(
        context: ContextRef<'_>,
        kind: MemoryKind,
        bytes: usize,
        placement: Placement,
    ) -> Result<Allocation<'_>> {
        let (base, size) = if placement != Placement::Physical {
            context.ranges.borrow_mut().reserve(bytes)?
        } else {
            if bytes == 0 || !bytes.is_multiple_of(ALIGN) {
                return Err(ContextError::InvalidSize);
            }
            (0, bytes)
        };
        // Construct the guard before locking RM so every failure drops the
        // lock before cleanup tries to reacquire it.
        let mut allocation = Allocation {
            context,
            base,
            bytes,
            handle: None,
            cpu: None,
            has_range: false,
            released: false,
        };
        let owner = &*allocation.context.owner;
        let mut rm = owner.rm.lock().map_err(|_| ContextError::Driver(999))?;
        let (class, mut params) = kind.request(rm.root().0, size);
        let handle = rm
            .alloc(owner.gpu, class, &mut params)
            .map_err(|e| ContextError::Resource("allocate memory", e))?;
        allocation.handle = Some(handle);
        if params.address(64) < size as u64 {
            return Err(ContextError::InvalidSize);
        }
        if placement == Placement::CpuAndGpu {
            allocation.cpu = Some(cpu_map(
                &rm,
                owner,
                handle,
                size,
                super::MapKind::Memory(kind),
            )?);
        }
        if placement == Placement::Physical {
            drop(rm);
            return Ok(allocation);
        }
        create_range(allocation.context.uvm(), base, size)?;
        allocation.has_range = true;
        map_range(allocation.context.uvm(), &rm, owner, handle, base, size)?;
        drop(rm);
        Ok(allocation)
    }
}

impl Allocation<'_> {
    /// The Driver API reserves a separate high VA arena. Make the
    /// reservation inaccessible until a read/write mapping is requested.
    #[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
    pub(crate) fn reserve_at(&mut self, base: u64) -> Result<()> {
        if self.has_range || self.base != 0 || base < END {
            return Err(ContextError::InvalidSize);
        }
        create_range(self.context.uvm(), base, self.bytes)?;
        self.has_range = true;
        self.base = base;
        Ok(())
    }

    #[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
    pub(crate) fn enable_access(&self) -> Result<()> {
        if !self.has_range || self.base < END {
            return Err(ContextError::InvalidSize);
        }
        let owner = &*self.context.owner;
        let rm = owner.rm.lock().map_err(|_| ContextError::Driver(999))?;
        map_range(
            self.context.uvm(),
            &rm,
            owner,
            self.handle.ok_or(ContextError::InvalidContext)?,
            self.base,
            self.bytes,
        )
    }

    #[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
    pub(crate) fn unmap_physical(&mut self) -> Result<()> {
        if !self.has_range || self.base < END {
            return Err(ContextError::InvalidSize);
        }
        if self
            .context
            .submission
            .as_ref()
            .is_some_and(|s| s.pending.get())
        {
            return Err(ContextError::Timeout);
        }
        let mut params = Packet::<16>::zeroed();
        params.u64(0, self.base);
        uvm(self.context.uvm(), 0x22, &mut params, 8)?;
        self.base = 0;
        self.has_range = false;
        Ok(())
    }

    /// Raw CPU mapping, null for GPU-only storage. Valid until free.
    pub fn cpu_address(&self) -> *mut std::ffi::c_void {
        self.cpu
            .as_ref()
            .map_or(std::ptr::null_mut(), |m| m.ptr.as_ptr())
    }

    pub fn len_bytes(&self) -> usize {
        self.bytes
    }

    pub fn gpu_address(&self) -> u64 {
        self.base
    }

    pub(super) fn check(&self, offset: usize, len: usize) -> Result<()> {
        if offset > self.bytes || len > self.bytes - offset {
            return Err(ContextError::OutOfBounds);
        }
        Ok(())
    }

    /// CPU writes only. Does not enqueue a CUDA copy.
    pub fn write(&mut self, offset: usize, data: &[u8]) -> Result<()> {
        self.check(offset, data.len())?;
        let ptr = self
            .cpu
            .as_ref()
            .ok_or(ContextError::InvalidContext)?
            .ptr
            .cast::<u8>()
            .as_ptr();
        let mut written = 0;
        if offset.is_multiple_of(8) {
            // The mapping is page aligned. Keep device-visible writes
            // volatile but publish aligned bank data eight bytes at a time.
            for chunk in data.as_chunks::<8>().0 {
                // SAFETY: each complete chunk is aligned and in bounds.
                unsafe {
                    ptr.add(offset + written)
                        .cast::<u64>()
                        .write_volatile(u64::from_ne_bytes(*chunk))
                };
                written += 8;
            }
        }
        for &byte in &data[written..] {
            // SAFETY: the checked region lies in the live writable mapping.
            unsafe { ptr.add(offset + written).write_volatile(byte) };
            written += 1;
        }
        Ok(())
    }

    /// CPU reads only. No implicit device synchronization.
    pub fn read(&self, offset: usize, data: &mut [u8]) -> Result<()> {
        self.check(offset, data.len())?;
        let ptr = self
            .cpu
            .as_ref()
            .ok_or(ContextError::InvalidContext)?
            .ptr
            .cast::<u8>()
            .as_ptr();
        for (i, byte) in data.iter_mut().enumerate() {
            // SAFETY: the checked region lies in the live readable mapping.
            *byte = unsafe { ptr.add(offset + i).read_volatile() };
        }
        Ok(())
    }

    /// Poll a dedicated, aligned one-word semaphore on this CPU mapping.
    /// The caller must arrange a fresh payload before each release. A timeout
    /// does not cancel work or authorize buffer reuse.
    pub fn wait_for_word(&self, offset: usize, payload: u32, timeout: Duration) -> Result<()> {
        self.check(offset, 4)?;
        if !offset.is_multiple_of(4) {
            return Err(ContextError::Unaligned);
        }
        let base = self
            .cpu
            .as_ref()
            .ok_or(ContextError::InvalidContext)?
            .ptr
            .cast::<u8>()
            .as_ptr();
        let start = Instant::now();
        loop {
            // SAFETY: mmap is page aligned and the checked offset addresses a
            // complete aligned word. Read in one access, never byte by byte.
            let word = unsafe { base.add(offset).cast::<u32>().read_volatile() };
            if word == payload {
                std::sync::atomic::fence(std::sync::atomic::Ordering::Acquire);
                return Ok(());
            }
            if start.elapsed() >= timeout {
                return Err(ContextError::Timeout);
            }
            std::thread::yield_now();
        }
    }

    /// Report teardown errors to the caller. Drop also cleans up on early exit.
    pub fn free(mut self) -> Result<()> {
        self.release()
    }

    fn release(&mut self) -> Result<()> {
        if self.released {
            return Ok(());
        }
        self.released = true;
        if self
            .context
            .submission
            .as_ref()
            .is_some_and(|s| s.pending.get())
        {
            if let Some(handle) = self.handle.take() {
                self.context.deferred.borrow_mut().push(handle);
            }
            return Err(ContextError::Timeout);
        }
        if self.has_range {
            let mut params = Packet::<16>::zeroed();
            params.u64(0, self.base);
            // Keep the VA reserved on failure, even if the caller drops us.
            if let Err(error) = uvm(self.context.uvm(), 0x22, &mut params, 8) {
                // UVM may still hold the mapping. Defer RM teardown until
                // the context closes its UVM fds.
                if let Some(handle) = self.handle.take() {
                    self.context.deferred.borrow_mut().push(handle);
                }
                return Err(error);
            }
            self.has_range = false;
        }
        drop(self.cpu.take());
        if let Some(handle) = self.handle {
            let owner = &self.context.owner;
            let rm = owner.rm.lock().unwrap_or_else(|e| e.into_inner());
            if let Err(error) = rm.free(owner.gpu, handle) {
                self.context.deferred.borrow_mut().push(handle);
                return Err(ContextError::Resource("free memory", error));
            }
        }
        self.context.ranges.borrow_mut().0.remove(&self.base);
        Ok(())
    }
}

impl Drop for Allocation<'_> {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_overflow_and_exhaustion() {
        let mut ranges = Ranges::default();
        for invalid in [0, usize::MAX, (END - BASE) as usize + 1] {
            assert!(ranges.reserve(invalid).is_err());
        }
        assert_eq!(ranges.reserve((END - BASE) as usize).unwrap().0, BASE);
        assert!(ranges.reserve(1).is_err());
    }

    #[test]
    fn reuses_holes_without_overlapping_neighbors() {
        let mut ranges = Ranges::default();
        let first = ranges.reserve(1).unwrap();
        assert_eq!(first, (BASE, ALIGN));
        let second = ranges.reserve(ALIGN + 1).unwrap();
        let third = ranges.reserve(ALIGN).unwrap();
        assert_eq!(third.0, BASE + 3 * ALIGN as u64);
        ranges.0.remove(&second.0);
        assert!(ranges.reserve(3 * ALIGN).unwrap().0 > third.0);
        assert_eq!(ranges.reserve(2 * ALIGN).unwrap(), second);
    }

    #[test]
    fn memory_requests_keep_locations_distinct() {
        let (class, host) = MemoryKind::PinnedHost.request(12, ALIGN);
        assert_eq!(class, 0x3e);
        assert_eq!((host.word(24) >> 25) & 3, 1);
        assert_eq!(host.word(8) & 0x10000, 0);
        let (class, dev) = MemoryKind::Device.request(12, ALIGN);
        assert_eq!(class, 0x40);
        assert_eq!((dev.word(24) >> 25) & 3, 0);
        for req in [host, dev] {
            assert_eq!(req.word(0), 12);
            assert_eq!(req.address(64), ALIGN as u64);
        }
    }
}
