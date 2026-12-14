//! Synchronous C5B5 and C5C0 operations on a single compute channel.
use super::{
    Allocation, Context, ContextDevice, ContextError, DeviceConnection, MapKind, Mapping,
    MemoryKind, RING_ENTRIES, Result, RmClient, USERD_OFFSET, cpu_map,
};
use crate::tu117_push::{EncodeError, PushBuffer};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{Ordering, fence};
use std::time::Duration;

const FENCE: usize = 4096;
const DOORBELL: usize = 0x90;

pub(super) struct Submission {
    mmio: Mapping,
    token: u32,
    pub(super) pending: Cell<bool>,
    bound: Cell<bool>,
    #[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
    compute_span: Cell<Option<u64>>,
}

impl Submission {
    pub(super) fn open(
        device: &DeviceConnection,
        handle: &mut Option<u32>,
        rm: &mut RmClient,
        channel: u32,
    ) -> Result<Self> {
        let usermode = rm
            .alloc_usermode(device.subdevice)
            .map_err(|e| ContextError::Resource("USERMODE_A", e))?;
        *handle = Some(usermode);
        let mmio = cpu_map(rm, device, usermode, 65536, MapKind::Usermode)?;
        let engine = rm
            .alloc(channel, 0xc5b5, &mut 0u32)
            .map_err(|e| ContextError::Resource("copy engine", e))?;
        let mut info = [engine, 0, 0, 0];
        rm.control(channel, 0x906f0101, &mut info)
            .map_err(|e| ContextError::Resource("copy class", e))?;
        if info[1] != 0xc5b5 {
            return Err(ContextError::UnsupportedDevice);
        }
        let mut token = 0u32;
        rm.control(channel, 0xc36f0108, &mut token)
            .map_err(|e| ContextError::Resource("work submit token", e))?;
        Ok(Self {
            mmio,
            token,
            pending: Cell::new(false),
            bound: Cell::new(false),
            #[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
            compute_span: Cell::new(None),
        })
    }
}

impl Context {
    /// Create a scheduled channel with the optional GR copy engine.
    pub fn create_for_copy(index: usize) -> Result<Self> {
        ContextDevice::connect(index, false)?.create(true)
    }

    /// Reserve private command and completion storage for synchronous copies.
    pub fn copy_queue(&self) -> Result<CopyQueue<'_>> {
        self.submission
            .as_ref()
            .ok_or(ContextError::InvalidContext)?;
        Ok(CopyQueue {
            buffer: self.allocate(MemoryKind::PinnedHost, FENCE + 32)?,
        })
    }

    /// Keep command storage for the lifetime of an API context handle.
    pub fn copy_queue_shared(self: &Rc<Self>) -> Result<CopyQueue<'static>> {
        self.submission
            .as_ref()
            .ok_or(ContextError::InvalidContext)?;
        Ok(CopyQueue {
            buffer: self.allocate_shared(MemoryKind::PinnedHost, FENCE + 32)?,
        })
    }
}

/// Serial, context-local transfers and grids. No arbitrary command stream submission.
pub struct CopyQueue<'a> {
    buffer: Allocation<'a>,
}

impl CopyQueue<'_> {
    fn address(&self, allocation: &Allocation<'_>, offset: usize, bytes: u32) -> Result<u64> {
        if !std::ptr::eq(&*self.buffer.context, &*allocation.context) {
            return Err(ContextError::InvalidContext);
        }
        allocation.check(offset, bytes as usize)?;
        Ok(allocation.gpu_address() + offset as u64)
    }

    pub fn synchronize(&mut self) -> Result<()> {
        self.run(|_| Ok(()))
    }

    pub fn fill(
        &mut self,
        dst: &mut Allocation<'_>,
        offset: usize,
        value: u8,
        bytes: u32,
    ) -> Result<()> {
        let dst = self.address(dst, offset, bytes)?;
        self.run(|pb| pb.memset8(dst, value, bytes))
    }

    pub fn copy(
        &mut self,
        dst: &mut Allocation<'_>,
        dst_offset: usize,
        src: &Allocation<'_>,
        src_offset: usize,
        bytes: u32,
    ) -> Result<()> {
        let dst = self.address(dst, dst_offset, bytes)?;
        let src = self.address(src, src_offset, bytes)?;
        self.run(|pb| pb.copy(dst, src, bytes))
    }

    /// Copy disjoint ranges of one mapping under a single exclusive borrow.
    pub fn copy_within(
        &mut self,
        buffer: &mut Allocation<'_>,
        dst_offset: usize,
        src_offset: usize,
        bytes: u32,
    ) -> Result<()> {
        let dst = self.address(buffer, dst_offset, bytes)?;
        let src = self.address(buffer, src_offset, bytes)?;
        self.run(|pb| pb.copy(dst, src, bytes))
    }

    /// Submit one batch of pitched rows. A 64-row batch fits before the 4 KiB fence.
    ///
    /// # Safety
    /// The caller must hold the owning session lock and validate the full
    /// source and destination ranges, including pitches, before submission.
    #[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
    pub(crate) unsafe fn copy_rows(
        &mut self,
        rows: impl Iterator<Item = (u64, u64)>,
        width: u32,
    ) -> Result<()> {
        self.run(|pb| {
            for (dst, src) in rows {
                pb.copy(dst, src, width)?;
            }
            Ok(())
        })
    }

    fn run(
        &mut self,
        encode: impl FnOnce(&mut PushBuffer) -> std::result::Result<(), EncodeError>,
    ) -> Result<()> {
        let mut pb = self.begin()?;
        encode(&mut pb).map_err(ContextError::Encode)?;
        pb.release(self.buffer.gpu_address() + FENCE as u64, 1)
            .map_err(ContextError::Encode)?;
        self.submit(pb, false)
    }

    #[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
    pub(crate) fn launch(
        &mut self,
        grid: &crate::tu117_push::compute::Grid,
        scratch: &mut Allocation<'_>,
    ) -> Result<()> {
        use crate::tu117_push::compute::{LOCAL_BYTES, SPAN_BYTES};
        let span = self.address(scratch, 0, SPAN_BYTES + LOCAL_BYTES + 256)?;
        let local = span + u64::from(SPAN_BYTES);
        let qmd = local + u64::from(LOCAL_BYTES);
        let completion = self.buffer.gpu_address() + FENCE as u64;
        let descriptor = grid
            .descriptor(completion, 1)
            .map_err(ContextError::Encode)?;
        let mut pb = self.begin()?;
        // These channel methods depend only on the scratch mapping. Copy
        // submissions bind a different subchannel and leave them untouched.
        let state = self.buffer.context.submission.as_ref().unwrap();
        if state.compute_span.get() != Some(span) {
            pb.compute_setup(local, span)
                .map_err(ContextError::Encode)?;
        }
        pb.inline_grid(qmd, &descriptor)
            .map_err(ContextError::Encode)?;
        pb.report_grid(completion + 16)
            .map_err(ContextError::Encode)?;
        self.submit(pb, true)?;
        self.buffer
            .context
            .submission
            .as_ref()
            .unwrap()
            .compute_span
            .set(Some(span));
        Ok(())
    }

    fn begin(&self) -> Result<PushBuffer> {
        let state = self.buffer.context.submission.as_ref().unwrap();
        if state.pending.get() {
            return Err(ContextError::Timeout);
        }
        let mut pb = PushBuffer::default();
        if !state.bound.get() {
            pb.bind_compute();
            pb.bind_copy();
        }
        Ok(pb)
    }

    fn submit(&mut self, pb: PushBuffer, compute: bool) -> Result<()> {
        let (_, put) = self.buffer.context.gpfifo_indices();
        if put >= RING_ENTRIES {
            return Err(ContextError::InvalidContext);
        }
        let base = self.buffer.gpu_address();
        let entry = pb.gpfifo_entry(base).map_err(ContextError::Encode)?;
        // The recorded C5C0 entry uses SYNC_WAIT.
        let entry = entry | (u64::from(compute) << 41);
        if std::mem::size_of_val(pb.words()) > FENCE {
            return Err(ContextError::InvalidSize);
        }
        self.buffer.write(FENCE, &[0; 32])?;
        // SAFETY: the private pinned command buffer is mapped and idle,
        // page-aligned and checked above. The host and GPFIFO are both
        // little-endian on this Linux amd64 target. Publish after the fence.
        unsafe {
            std::ptr::copy_nonoverlapping(
                pb.words().as_ptr(),
                self.buffer.cpu_address().cast::<u32>(),
                pb.words().len(),
            );
        }
        let ring = self
            .buffer
            .context
            .cpu
            .as_ref()
            .unwrap()
            .ptr
            .cast::<u8>()
            .as_ptr();
        let state = self.buffer.context.submission.as_ref().unwrap();
        let mmio = state.mmio.ptr.cast::<u8>().as_ptr();
        let next = (put + 1) % RING_ENTRIES;
        state.pending.set(true);
        // SAFETY: the single producer has at most one outstanding entry.
        // PUT is range checked. Ring, USERD and the write-only USERMODE
        // aperture are page aligned and owned until the context is dropped.
        unsafe {
            ring.cast::<u64>().add(put as usize).write_volatile(entry);
            fence(Ordering::SeqCst);
            ring.add(USERD_OFFSET + 0x8c)
                .cast::<u32>()
                .write_volatile(next);
            fence(Ordering::SeqCst);
            mmio.add(DOORBELL).cast::<u32>().write_volatile(state.token);
            fence(Ordering::SeqCst);
        }
        // A failed wait poisons the entire context, including other queues.
        self.buffer
            .wait_for_word(FENCE, 1, Duration::from_secs(2))?;
        if compute {
            self.buffer
                .wait_for_word(FENCE + 16, 1, Duration::from_secs(2))?;
        }
        state.pending.set(false);
        state.bound.set(true);
        Ok(())
    }
}
